//! A test run while it goes on (run_alone.rs): it films the app, asks it for one thing after another, and notices when the
//! app closes or stops answering, or when you stop it.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

use chrono::Local;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::ask::{self, Answer, GO, Kind, RUN, SURE};
use crate::capture::AFTER;
use crate::error::Result;
use crate::plan_page::changed;
use crate::run_alone::{Going, Todo};
use crate::run_film::{self, LONGEST, Log};
use crate::run_speed::Speeds;
use crate::run_step::{InTheApp, do_all};
use crate::running::{self, Running};
use crate::state::{Dogear, Recording};
use crate::story_kept::Its;
use crate::target::{self, Target};
use crate::test_run::{Cut, RanStep};
use crate::test_run_steps::Task;
use crate::there::has_numbers;
use crate::{strip, told, windows};

const LOOK_EVERY: Duration = Duration::from_millis(50);
/// An app that's fine says what became of a command long before this. One that's loading doesn't say anything meanwhile.
const ANSWERS_IN: Duration = Duration::from_secs(15);
/// After this long without a word it has stopped answering.
const HUNG_AFTER: Duration = Duration::from_secs(60);
/// An app can close its window and open it again, for another way to fill the screen.
const OPENS_AGAIN_IN: Duration = Duration::from_secs(3);
/// How long the first picture of the app can take.
const SHOWS_IN: Duration = Duration::from_secs(5);
/// How often Dogear looks how fast the app runs. That's as often as an app says it.
const MEASURES_EVERY: Duration = Duration::from_millis(500);
/// What an app says is about the last second, so until then it can be from before it had the keyboard.
const MEASURES_AFTER: Duration = Duration::from_secs(1);

/// A run, in the app that it's in.
pub struct InApp {
    pub app: AppHandle,
    pub going: Arc<Going>,
    /// What you call the app.
    pub name: String,
    pub live: PathBuf,
    pub pid: u32,
    pub window: Target,
    /// Your story is aside, and comes back at the end.
    pub keeps: bool,
    /// Where the films go.
    pub folder: PathBuf,
    pub at: AtStep,
}

/// What's about the step that it's at.
pub struct AtStep {
    since: Instant,
    /// You said yes to what its commands do, before the run began.
    sure: bool,
    speeds: Speeds,
    measured: Instant,
    /// Since when the app has the keyboard.
    in_front: Option<Instant>,
}

impl Default for AtStep {
    fn default() -> Self {
        let now = Instant::now();
        Self { since: now, sure: false, speeds: Speeds::default(), measured: now, in_front: None }
    }
}

impl InApp {
    pub fn go(mut self, steps: &[Todo]) {
        let app = self.app.clone();
        let dogear = app.state::<Dogear>();
        let saving = dogear.saving.start();
        target::bring_up(self.window.hwnd);
        let cut = self.each(&dogear, steps).err();
        let usual = Duration::from_secs(dogear.settings().seconds);
        dogear.recorder.keep_for(usual + AFTER);
        if self.keeps {
            self.brings_back(&dogear, cut);
        }
        let Going { project, name, .. } = &*self.going;
        // If the plan is gone, nobody asks how it went.
        let _ = dogear.store.end_test_run(project, name, cut, Local::now());
        drop(saving);
        dogear.alone.is_over();
        let _ = changed(&app);
        // You left it alone, or you're looking at the notebook. Anywhere else, what you're doing stays in front.
        let is_ours = |front: Target| front.pid == self.pid || front.pid == std::process::id();
        if target::front().is_none_or(is_ours) {
            strip::close(&app);
            windows::show_notebook(&app);
        } else {
            strip::run_is_over(&app, steps.len());
        }
    }

    /// Your story comes back, however the run went. Until the app is open again there's nothing else to do in it.
    fn brings_back(&self, dogear: &Dogear, cut: Option<Cut>) {
        let Going { project, name, leaves, .. } = &*self.going;
        if cut == Some(Cut::Closed) {
            // There's nobody to ask. Once it's open again, you're offered it.
            dogear.stories.look_again(self.pid);
            return;
        }
        let _ = dogear.store.run_brings_back(project, name);
        let _ = changed(&self.app);
        strip::story_comes_back(&self.app);
        let its = Its { live: &self.live, pid: self.pid, name: &self.name };
        let came = its.back(&dogear.settings(), || !leaves.load(Ordering::Acquire));
        dogear.stories.came_back(self.pid, project, came);
    }

    fn each(&mut self, dogear: &Dogear, steps: &[Todo]) -> std::result::Result<(), Cut> {
        let stamp = Local::now().format("%Y-%m-%d-%H%M%S");
        for (number, step) in (1..).zip(steps) {
            let (going, app) = (self.going.clone(), self.app.clone());
            let (project, name) = (going.project.as_str(), going.name.as_str());
            // The plan is gone, or nothing can be written any more. There's nobody to tell.
            dogear.store.run_goes_to(project, name, &step.key).map_err(|_| Cut::Stopped)?;
            let _ = changed(&app);
            strip::run_is_at(&app, (number, steps.len()), &step.title);
            let filming = self.film(dogear);
            let log = Log::of(&self.live, self.pid);
            self.at = AtStep { sure: !step.sure.is_empty(), in_front: self.at.in_front, ..AtStep::default() };
            let mut ran = RanStep { step: step.key.clone(), left: step.left.clone(), ..RanStep::default() };
            let mut ended = do_all(self, &step.tasks, &mut ran);
            ran.speed = self.at.speeds.whole();
            let recorded = dogear.recorder.recorded(self.window.hwnd);
            let clip = recorded.map(|it| it.clip(Instant::now(), self.so_far().min(LONGEST))).unwrap_or_default();
            {
                let _one = dogear.saving.one_clip();
                run_film::keep(&self.folder, &format!("{stamp}-{number:03}"), clip, log.as_ref(), &mut ran);
            }
            if let (Err(problem), true) = (filming, ran.film.is_empty()) {
                ran.unfilmed = problem.to_string();
            }
            if ended.is_ok() {
                ended = self.still_answers();
            }
            dogear.store.keep_ran(project, name, ran).map_err(|_| Cut::Stopped)?;
            ended?;
        }
        Ok(())
    }

    /// Makes sure that the app is recorded, for as long as a film can be. You can have gone elsewhere since.
    fn film(&self, dogear: &Dogear) -> Result<()> {
        dogear.recorder.follow(self.window.hwnd, LONGEST)?;
        dogear.recorder.keep_for(LONGEST + Duration::from_secs(1));
        let window = Some(self.window.clone());
        dogear.set_recording(&self.app, Recording { window, ..Recording::default() });
        let since = Instant::now();
        while dogear.recorder.latest().is_none() && since.elapsed() < SHOWS_IN {
            thread::sleep(LOOK_EVERY);
        }
        Ok(())
    }

    /// The app runs, and nobody stopped it.
    fn goes_on(&mut self) -> std::result::Result<(), Cut> {
        let dogear = self.app.state::<Dogear>();
        if self.going.stop.load(Ordering::Acquire) || dogear.settings().paused {
            return Err(Cut::Stopped);
        }
        let since = Instant::now();
        while !target::there(&self.window) {
            if let Some(window) = target::same_again(&self.window) {
                self.window = window;
                let _ = self.film(&dogear);
            } else if since.elapsed() > OPENS_AGAIN_IN {
                return Err(Cut::Closed);
            } else {
                thread::sleep(LOOK_EVERY);
            }
        }
        self.measure();
        Ok(())
    }

    /// Looks now and then how fast the app runs.
    fn measure(&mut self) {
        if self.at.measured.elapsed() < MEASURES_EVERY {
            return;
        }
        self.at.measured = Instant::now();
        let has_keyboard = target::front().is_some_and(|front| front.pid == self.pid);
        let since = has_keyboard.then(|| self.at.in_front.unwrap_or_else(Instant::now));
        self.at.in_front = since;
        if let Some(said) = told::now(&self.live, self.pid) {
            self.at.speeds.take(&said, since.is_some_and(|since| since.elapsed() >= MEASURES_AFTER));
        }
    }

    /// Waits for an app that says nothing about itself any more, as one does that's loading.
    fn still_answers(&mut self) -> std::result::Result<(), Cut> {
        let since = Instant::now();
        while target::hangs(self.window.hwnd) || told::now(&self.live, self.pid).is_none() {
            self.goes_on()?;
            if since.elapsed() > HUNG_AFTER {
                return Err(Cut::Hung);
            }
            thread::sleep(LOOK_EVERY);
        }
        self.goes_on()
    }

    /// What to ask the app for, and what it can't do if it says no. Or why it isn't asked at all.
    fn asks(&self, task: &Task) -> std::result::Result<(&'static Kind, Value, String), String> {
        let (command, place) = match task {
            Task::Go(command) => (command.trim(), true),
            task => (task.command().map_or("", |command| command.trim()), false),
        };
        let settings = self.app.state::<Dogear>().settings();
        let all = running::said_in(&self.live, &settings, target::program);
        let now = all.into_iter().find(|(pid, _)| *pid == self.pid).map(|(_, app)| app);
        // One that says nothing now can be loading, so it's asked all the same.
        let can = |can: &dyn Fn(&Running) -> bool| now.as_ref().is_none_or(can);
        if place && has_numbers(command) && can(&|app| app.takes_you_there) {
            return Ok((&GO, json!({ "goThere": command }), "go there".into()));
        }
        if can(&|app| app.runs(command)) {
            let run = if self.at.sure { &SURE } else { &RUN };
            return Ok((run, command.into(), if place { "go there".into() } else { format!("run \"{command}\"") }));
        }
        Err(if place {
            format!("{} can't go there by itself yet.", self.name)
        } else {
            format!("{} doesn't run \"{command}\" by itself.", self.name)
        })
    }
}

impl InTheApp for InApp {
    fn ask(&mut self, task: &Task) -> std::result::Result<Answer, Cut> {
        self.goes_on()?;
        let (kind, wants, couldnt) = match self.asks(task) {
            Ok(asks) => asks,
            Err(why) => return Ok(Answer::No(why)),
        };
        let (live, pid, name) = (self.live.clone(), self.pid, self.name.clone());
        let mut cut = None;
        let answer = ask::patiently(&live, pid, (kind, wants), (&name, &couldnt), |since| {
            cut = self.goes_on().err().or((since > HUNG_AFTER).then_some(Cut::Hung));
            // It goes on telling about itself, so this is something that it never answers.
            let is_silent = || told::now(&live, pid).is_none();
            cut.is_none() && (since < ANSWERS_IN || is_silent())
        });
        match (answer, cut) {
            (Ok(Some(answer)), _) => Ok(answer),
            (_, Some(cut)) => Err(cut),
            (Ok(None), None) => Ok(Answer::No(format!("{name} didn't say that it did."))),
            (Err(problem), None) => Ok(Answer::No(problem.to_string())),
        }
    }

    fn wait(&mut self, long: Duration) -> std::result::Result<(), Cut> {
        let since = Instant::now();
        loop {
            self.goes_on()?;
            let left = long.saturating_sub(since.elapsed());
            if left.is_zero() {
                return Ok(());
            }
            thread::sleep(left.min(LOOK_EVERY));
        }
    }

    fn so_far(&self) -> Duration {
        self.at.since.elapsed()
    }
}
