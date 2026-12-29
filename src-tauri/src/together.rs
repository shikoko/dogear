//! Keeps the shared projects on this PC and where they're shared the same (copy/src/shared.rs says how): the ones that you
//! share, and the ones that somebody shares with you. It's a part of what the cloud copy's thread does (cloud.rs).

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use dogear_copy::shared::{Following, Now, OfProject, Shares, Together, settle_out};
use dogear_copy::{Kept, Problem, Result};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};

use crate::cloud::{AGAIN, EVERY, SELDOM};
use crate::on_pc::{self, OnPc};
use crate::person_key;
use crate::plan_lock;
use crate::state::Dogear;

/// Sent to the windows when something about the shared projects changed.
pub const TOGETHER: &str = "together";

/// How often it's written down when only the times are different.
const WRITTEN: Duration = Duration::from_secs(5 * 60);

/// How it went the last time with one cloud copy that has shared projects.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Went {
    pub offline: bool,
    pub problem: String,
    /// Notes that are still to come or to be sent.
    pub left: usize,
}

#[derive(Default)]
pub struct Rounds {
    /// By the address of the cloud copy, which is empty for your own.
    all: BTreeMap<String, One>,
    written: Option<Instant>,
}

struct One {
    following: Following,
    /// When it's time again, also if nothing changed here.
    next: Instant,
}

impl Rounds {
    /// Your own cloud copy is another one now.
    pub fn forget_own(&mut self) {
        self.all.remove("");
    }

    /// Does a round with each cloud copy that it's time for, or with all if something changed here.
    pub fn turn(&mut self, app: &AppHandle, dogear: &Dogear, is_new: bool) {
        let kept = dogear.cloud.known().kept.clone();
        let addresses: BTreeSet<_> = kept.shared.iter().map(|it| it.at.clone()).collect();
        self.all.retain(|at, _| addresses.contains(at));
        for at in addresses {
            if !is_new && self.all.get(&at).is_some_and(|one| Instant::now() < one.next) {
                continue;
            }
            let shared: Vec<_> = kept.shared.iter().filter(|it| it.at == at).collect();
            let begun = Instant::now();
            let result = self.round(app, dogear, &kept, &at, &shared);
            let wait = match &result {
                // It doesn't get better by itself.
                Ok(now) if now.projects.values().flatten().any(|of| !of.problem.is_empty()) => SELDOM,
                Ok(_) => EVERY,
                Err(Problem::Offline) => AGAIN,
                Err(_) => SELDOM,
            };
            if let Some(one) = self.all.get_mut(&at) {
                one.next = Instant::now() + wait;
            }
            self.learn(app, dogear, &at, result, begun);
        }
    }

    fn round(&mut self, app: &AppHandle, dogear: &Dogear, kept: &Kept, at: &str, shared: &[&Together]) -> Result<Now> {
        let one = match self.all.remove(at) {
            Some(one) => one,
            None => One { following: Following::new(person_key::server(kept, at)?), next: Instant::now() },
        };
        let one = self.all.entry(at.into()).or_insert(one);
        let projects: Vec<Shares> = shared.iter().map(|it| it.shares()).collect();
        let on_pc = on_pc::all(dogear.store.root());
        let pcs = shared.iter().filter_map(|it| Some((it.here.clone(), about(on_pc.get(&it.here)?)?))).collect();
        let mut now = one.following.round(&dogear.store, &projects, &pcs, &mut |left| {
            let (stop, is_news) = {
                let mut known = dogear.cloud.known();
                let went = known.went.entry(at.into()).or_default();
                let is_news = std::mem::replace(&mut went.left, left) != left;
                (known.is_wanted(), is_news)
            };
            if is_news {
                let _ = app.emit(TOGETHER, ());
            }
            !stop
        })?;
        // It may have stopped before your last answers were there.
        if !dogear.cloud.known().is_wanted() {
            for it in shared {
                if let Some(Some(of)) = now.projects.get_mut(&it.here) {
                    plan_lock::give_back(dogear, &one.following.server, it, now.me, of);
                }
            }
        }
        Ok(now)
    }

    /// Remembers how it went, and tells the windows if that's news.
    fn learn(&mut self, app: &AppHandle, dogear: &Dogear, at: &str, result: Result<Now>, begun: Instant) {
        let went = Went {
            offline: matches!(result, Err(Problem::Offline)),
            problem: match &result {
                Ok(_) | Err(Problem::Offline) => String::new(),
                Err(problem) => problem.to_string(),
            },
            left: 0,
        };
        let (mut renamed, mut out) = (Vec::new(), Vec::new());
        let (is_news, others) = {
            let mut known = dogear.cloud.known();
            let mut others = false;
            let mut is_news = known.went.insert(at.into(), went.clone()) != Some(went);
            if let Ok(now) = result {
                for (here, of) in &now.projects {
                    let Some(it) = known.kept.shared.iter_mut().find(|it| it.at == at && it.here == *here) else {
                        continue;
                    };
                    match of {
                        Some(of) => {
                            let before = it.now.locks.clone();
                            is_news |= it.learn(&now, of.clone());
                            renamed.extend(new_name(dogear, it, of));
                            others |= plan_lock::learn(&dogear.store, &mut known, here, begun, before);
                        }
                        None => out.extend(known.kept.apart(here)),
                    }
                }
            }
            is_news |= !out.is_empty();
            let is_old = self.written.is_none_or(|at| at.elapsed() >= WRITTEN);
            if is_news || is_old {
                // It's the same again after the next round.
                let _ = known.kept.save(dogear.store.root());
                self.written = Some(Instant::now());
            }
            (is_news, others)
        };
        for (project, name, called) in renamed {
            if let Some(one) = self.all.get(at) {
                let _ = one.following.server.share(&project, &name, &called);
            }
        }
        for it in out {
            leave_here(app, dogear, &it);
        }
        if is_news {
            let _ = app.emit(TOGETHER, ());
        }
        if others {
            plan_lock::tell(app, dogear);
        }
    }
}

/// You call a project that you share something else than the others see.
fn new_name(dogear: &Dogear, it: &Together, of: &OfProject) -> Option<(String, String, String)> {
    let settings = dogear.settings();
    let name = settings.name_of(&it.here);
    let called = it.people.iter().find(|person| person.number == it.me)?.name.clone();
    (it.is_mine() && of.name != name).then(|| (it.there.clone(), name.into(), called))
}

/// What the others see of this PC: no folder and no names of files.
fn about(pc: &OnPc) -> Option<Value> {
    let version = pc.ran.as_ref().map(|ran| ran.version.clone()).unwrap_or_default();
    let git = pc.git.clone().unwrap_or_default();
    let is_known = !version.is_empty() || !git.commit.is_empty();
    is_known.then(|| json!({ "version": version, "branch": git.branch, "commit": git.commit, "behind": git.behind }))
}

/// The project isn't shared with this PC any more. One of your own stays as it is. Somebody else's goes to the Recycle Bin.
/// Gives what went wrong, in words.
pub fn leave_here(app: &AppHandle, dogear: &Dogear, it: &Together) -> String {
    let root = dogear.store.root();
    let _ = Following::forget(root, &it.here);
    if it.is_mine() {
        return String::new();
    }
    let name = dogear.settings().name_of(&it.here).to_string();
    let settled = dogear.change_settings(app, |settings| {
        settle_out(settings, it);
        Ok(())
    });
    let binned = dogear.store.bin_project(&it.here);
    let problem = settled.and(binned).err().map(|problem| problem.to_string()).unwrap_or_default();
    dogear.cloud.known().out.push(name);
    problem
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::on_pc::{Git, Ran};

    #[test]
    fn the_others_dont_see_your_folders_or_files() {
        assert_eq!(about(&OnPc::default()), None);
        let git = Git {
            branch: "lamps".into(),
            commit: "abc".into(),
            behind: Some(3),
            files: vec!["secret.txt".into()],
            ..Git::default()
        };
        let ran = Ran { version: "1.4".into(), folder: "D:\\Mine".into(), ..Ran::default() };
        let pc = OnPc { folder: "D:\\Mine".into(), git: Some(git), ran: Some(ran), ..OnPc::default() };
        let seen = about(&pc).unwrap();
        assert_eq!(seen, json!({ "version": "1.4", "branch": "lamps", "commit": "abc", "behind": 3 }));
    }
}
