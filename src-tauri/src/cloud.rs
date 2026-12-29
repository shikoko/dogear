//! Keeps the cloud copy up to date (copy/ says how). One thread does everything about it, one thing after another, so
//! that nothing is sent while the copy is being deleted. Nothing leaves this computer until you've set it up and turned
//! a project on, or joined somebody else's. together.rs has the projects that are shared.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use chrono::Local;
use dogear_copy::cloudflare::{Cloudflare, Made, Secrets};
use dogear_copy::round::Copying;
use dogear_copy::version::{can_set_up, replaces, version};
use dogear_copy::{Kept, Problem, turn_off};
use tauri::{AppHandle, Emitter, Manager};

use crate::cloud_key;
use crate::state::Dogear;
use crate::together::{Rounds, Went};
use crate::turns::lock;

/// Sent to the windows when something about the cloud copy changed.
pub const CLOUD: &str = "cloud";

/// How often it looks whether a note changed. It's copied once nothing has changed since the look before.
const LOOK_EVERY: Duration = Duration::from_secs(3);
/// An AI may have done something there.
pub const EVERY: Duration = Duration::from_secs(30);
/// The same while no project is turned on, and after something that won't be right a minute later.
pub const SELDOM: Duration = Duration::from_secs(5 * 60);
/// After Cloudflare couldn't be reached.
pub const AGAIN: Duration = Duration::from_secs(60);
/// How long a new server may take before its address works.
const NEW: Duration = Duration::from_secs(3 * 60);

/// What you asked for.
pub enum Wanted {
    SetUp { key: String },
    TurnOff,
}

pub struct Cloud {
    known: Mutex<Known>,
    wake: Condvar,
    /// Held while the thread does something.
    busy: Mutex<()>,
}

/// While it's there, the thread does nothing. After it, it looks at everything again.
pub struct Still<'a> {
    cloud: &'a Cloud,
    _busy: MutexGuard<'a, ()>,
}

#[derive(Default)]
pub struct Known {
    pub kept: Kept,
    pub wanted: Option<Wanted>,
    /// What's being done, while it's set up or deleted.
    pub step: String,
    /// Notes that are still to be sent.
    pub left: usize,
    /// It couldn't be reached the last time.
    pub offline: bool,
    pub problem: String,
    /// How it went with the shared projects, by the address of the cloud copy they're in.
    pub went: BTreeMap<String, Went>,
    /// The names of the projects that this PC isn't in any more, since Dogear was opened.
    pub out: Vec<String>,
    /// Plans that you've handed back, by their project's folder, until the server knows.
    pub back: BTreeSet<(String, String)>,
    /// When you last started a plan in a project, or handed one back (plan_lock.rs).
    pub locked: BTreeMap<String, Instant>,
    /// What's copied is something else now.
    changed: bool,
    /// How many want it to be still.
    stilled: usize,
}

impl Known {
    /// The thread should stop what it's doing, as you've asked for something.
    pub fn is_wanted(&self) -> bool {
        self.changed || self.stilled > 0
    }

    /// Your own cloud copy is new, or gone. What others share with you goes on.
    fn begin_again(&mut self, kept: Kept, problem: String) {
        self.went.remove("");
        (self.kept, self.problem) = (kept, problem);
        (self.wanted, self.left, self.offline) = (None, 0, false);
        self.step.clear();
    }
}

impl Cloud {
    pub fn open(root: &Path) -> Self {
        let known = Known { kept: Kept::load(root), ..Known::default() };
        Self { known: Mutex::new(known), wake: Condvar::new(), busy: Mutex::new(()) }
    }

    pub fn known(&self) -> MutexGuard<'_, Known> {
        lock(&self.known)
    }

    /// Asks the thread for something, or tells it that the projects aren't the same.
    pub fn ask(&self, app: &AppHandle, ask: impl FnOnce(&mut Known)) {
        self.learn(app, |known| {
            ask(known);
            known.changed = true;
        });
        self.wake.notify_all();
    }

    fn learn(&self, app: &AppHandle, learned: impl FnOnce(&mut Known)) {
        learned(&mut self.known());
        let _ = app.emit(CLOUD, ());
    }

    /// Waits until the thread is done with what it's doing, which it stops soon.
    pub fn still(&self) -> Still<'_> {
        self.known().stilled += 1;
        Still { cloud: self, _busy: lock(&self.busy) }
    }

    /// Waits a little, or until you ask for something. True if you did.
    fn wait(&self) -> bool {
        let waited = self.wake.wait_timeout_while(self.known(), LOOK_EVERY, |known| !known.changed);
        let (known, _) = waited.unwrap_or_else(PoisonError::into_inner);
        let mut known = self.wake.wait_while(known, |known| known.stilled > 0).unwrap_or_else(PoisonError::into_inner);
        std::mem::take(&mut known.changed)
    }
}

impl Drop for Still<'_> {
    fn drop(&mut self) {
        let mut known = self.cloud.known();
        known.stilled -= 1;
        known.changed = true;
        drop(known);
        self.cloud.wake.notify_all();
    }
}

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let rounds = Rounds::default();
        let mut keeper = Keeper { app, copying: None, rounds, next: Instant::now(), looked: 0, copied: 0 };
        loop {
            keeper.turn();
        }
    });
}

struct Keeper {
    app: AppHandle,
    /// None until the first time, and once something about the server is different.
    copying: Option<Copying>,
    rounds: Rounds,
    /// When it's time again, also if no note changed.
    next: Instant,
    /// How the notes were at the last look, and when they were copied.
    looked: u64,
    copied: u64,
}

impl Keeper {
    fn turn(&mut self) {
        let app = self.app.clone();
        let dogear = app.state::<Dogear>();
        let asked = dogear.cloud.wait();
        let _busy = lock(&dogear.cloud.busy);
        let (wanted, kept) = {
            let mut known = dogear.cloud.known();
            (known.wanted.take(), known.kept.clone())
        };
        let is_none = kept.projects.is_empty() && kept.shared.is_empty();
        let stamp = if is_none { 0 } else { dogear.store.stamp() };
        let still = std::mem::replace(&mut self.looked, stamp) == stamp;
        let is_new = asked || (still && stamp != self.copied);
        if is_new {
            self.copied = stamp;
        }
        match (wanted, &kept.made) {
            (Some(Wanted::SetUp { key }), None) => self.set_up(&dogear, &key),
            (Some(Wanted::TurnOff), Some(made)) => self.turn_off(&dogear, made),
            (_, Some(made)) if is_new || Instant::now() >= self.next => self.copy(&dogear, made, &kept),
            _ => {}
        }
        self.rounds.turn(&self.app, &dogear, is_new);
    }

    fn copy(&mut self, dogear: &Dogear, made: &Made, kept: &Kept) {
        let result = self.round(dogear, made, kept);
        self.next = Instant::now()
            + match &result {
                Ok(()) if kept.projects.is_empty() => SELDOM,
                Ok(()) => EVERY,
                Err(Problem::Offline) => AGAIN,
                Err(_) => SELDOM,
            };
        dogear.cloud.learn(&self.app, |known| {
            known.left = 0;
            known.offline = matches!(result, Err(Problem::Offline));
            known.problem = match &result {
                Ok(()) | Err(Problem::Offline) => String::new(),
                Err(problem) => problem.to_string(),
            };
        });
    }

    fn round(&mut self, dogear: &Dogear, made: &Made, kept: &Kept) -> Result<(), Problem> {
        let copying = match &mut self.copying {
            Some(copying) => copying,
            none => {
                let secrets = cloud_key::get(made)?;
                let copying = Copying::new(secrets.server(made)?);
                // A Dogear that was updated brings its own server. GitHub can have put a newer one there.
                if can_set_up() && replaces(&copying.server.news()?.version) {
                    let update = secrets.cloudflare().and_then(|cloudflare| cloudflare.update(made, &secrets));
                    if let Err(problem @ Problem::Offline) = update {
                        return Err(problem);
                    }
                    // Without the key, the server that's there goes on.
                    answers(&copying, |news| news.version == version());
                }
                none.insert(copying)
            }
        };
        let (app, cloud) = (&self.app, &dogear.cloud);
        let standing = copying.round(&dogear.store, &dogear.settings(), &kept.projects, &kept.mine(), &mut |left| {
            let (stop, news) = {
                let mut known = cloud.known();
                (known.is_wanted(), std::mem::replace(&mut known.left, left) != left)
            };
            if news {
                let _ = app.emit(CLOUD, ());
            }
            !stop
        })?;
        let mut known = cloud.known();
        let was = std::mem::replace(&mut known.kept.standing, standing);
        let now = Local::now();
        // It's written down now and then, for when Dogear opens without a connection.
        let old = known.kept.copied.is_none_or(|at| now - at > chrono::Duration::minutes(5));
        known.kept.copied = Some(now);
        if old || was != known.kept.standing {
            known.kept.save(dogear.store.root())?;
        }
        Ok(())
    }

    fn set_up(&mut self, dogear: &Dogear, key: &str) {
        let say = |step: &str| dogear.cloud.learn(&self.app, |known| known.step = step.into());
        let without = dogear.cloud.known().kept.without_a_copy();
        let result = Cloudflare::new(key).and_then(|cloudflare| {
            let (made, secrets) = cloudflare.set_up(&mut |step| say(step))?;
            let kept = Kept { made: Some(made.clone()), ..without.clone() };
            if let Err(problem) =
                cloud_key::keep(&made, &secrets).map_err(Problem::from).and_then(|()| kept.save(dogear.store.root()))
            {
                let _ = cloudflare.take_away(&made);
                cloud_key::forget(&made);
                return Err(problem);
            }
            // The first address in an account needs a certificate, which Cloudflare makes then.
            say("Waiting for the server to answer. A new one can take a few minutes");
            self.first_answer(&made, &secrets);
            Ok(kept)
        });
        self.copying = None;
        self.rounds.forget_own();
        dogear.cloud.learn(&self.app, |known| match result {
            Ok(kept) => known.begin_again(kept, String::new()),
            Err(problem) => known.begin_again(without, problem.to_string()),
        });
    }

    /// Asking too early can make Windows remember that there's no such address, so it waits a little first.
    fn first_answer(&self, made: &Made, secrets: &Secrets) {
        if let Ok(server) = secrets.server(made) {
            thread::sleep(LOOK_EVERY * 2);
            answers(&Copying::new(server), |_| true);
        }
    }

    fn turn_off(&mut self, dogear: &Dogear, made: &Made) {
        self.copying = None;
        self.rounds.forget_own();
        self.next = Instant::now() + SELDOM;
        let result = match cloud_key::get(made).map_err(Problem::from) {
            Ok(secrets) => secrets.server(made).and_then(|server| turn_off(&server, &secrets.cloudflare()?, made)),
            // Without the key there's nothing Dogear can do there.
            Err(_) => Ok(format!(
                "The key for the cloud copy isn't with your Windows passwords any more, so Dogear can't delete the copy. \
                 Delete everything called {} in your Cloudflare account.",
                made.name
            )),
        };
        let kept = dogear.cloud.known().kept.without_a_copy();
        let done = result.and_then(|left| kept.save(dogear.store.root()).map(|()| left));
        if done.is_ok() {
            cloud_key::forget(made);
        }
        dogear.cloud.learn(&self.app, |known| match done {
            Ok(left) => known.begin_again(kept, left),
            Err(problem) => {
                known.step.clear();
                known.problem =
                    format!("{problem} Nothing new is copied any more. Try again later to delete the copy.");
            }
        });
    }
}

/// Waits for an answer like this from the server, but not for ever.
fn answers(copying: &Copying, right: impl Fn(&dogear_copy::server::News) -> bool) -> bool {
    let begun = Instant::now();
    while begun.elapsed() < NEW {
        if copying.server.news().is_ok_and(|news| right(&news)) {
            return true;
        }
        thread::sleep(LOOK_EVERY);
    }
    false
}
