//! Keeps your story in the app safe round a test run. The app puts it aside before the first step (`story keep`), and brings
//! it back after the last one (`story back`), also if the run was stopped or something failed. Dogear gives both by itself,
//! and you see them before you start. They're never in a plan (plan_check.rs). `docs/telling-dogear.md` says what the app has
//! to do.

use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use crate::ask::{self, Answer, RUN};
use crate::error::{Error, Result};
use crate::running;
use crate::settings::Settings;
use crate::target;
use crate::test_run_steps::{BACK, KEEP};

/// What you say yes to if the app knows none of this. lib/story.ts has the same words.
pub const NOT_KEPT: &str =
    "This version can't keep your story safe, so what the run changes stays changed. Start it anyway?";
/// What an app says to `story back` if its story isn't aside.
const NOTHING_KEPT: &str = "no test run";

const LOOK_EVERY: Duration = Duration::from_millis(100);
const ANSWERS_IN: Duration = Duration::from_secs(15);
/// The app says that it did it, and a moment later it starts to open everything again.
const STARTS_IN: Duration = Duration::from_secs(3);
/// How long that can take.
const OPENS_IN: Duration = Duration::from_secs(120);

/// The app, and what you call it.
pub struct Its<'a> {
    pub live: &'a Path,
    pub pid: u32,
    pub name: &'a str,
}

impl Its<'_> {
    fn ask(&self, command: &str, couldnt: &str) -> std::result::Result<(), String> {
        let goes_on = |since| since < ANSWERS_IN && target::program(self.pid).is_some();
        match ask::patiently(self.live, self.pid, (&RUN, command.into()), (self.name, couldnt), goes_on) {
            Ok(Some(Answer::Did(_))) => Ok(()),
            Ok(Some(Answer::No(why))) => Err(why),
            Ok(None) => Err(format!("{} didn't answer.", self.name)),
            Err(problem) => Err(problem.to_string()),
        }
    }

    /// Before the first step. Without it nothing starts.
    pub fn keep(&self) -> Result<()> {
        self.ask(KEEP, "keep your story safe").map_err(|why| Error::said(format!("The run didn't start. {why}")))
    }

    /// Everything in the app opens again for that, and until it has, the app can't do anything else. `waits` is false once
    /// there's no time for it.
    pub fn back(&self, settings: &Settings, waits: impl Fn() -> bool) -> std::result::Result<(), String> {
        match self.ask(BACK, "bring your story back") {
            Err(why) if !is_nothing(&why) => return Err(why),
            Err(_) => return Ok(()),
            Ok(()) => {}
        }
        let since = Instant::now();
        let mut opening = Opening::default();
        let runs = || {
            let all = running::said_in(self.live, settings, target::program);
            all.iter().any(|(pid, app)| *pid == self.pid && app.runs(KEEP))
        };
        while waits() && target::program(self.pid).is_some() && !opening.is_over(runs(), since.elapsed()) {
            thread::sleep(LOOK_EVERY);
        }
        Ok(())
    }
}

/// The story wasn't aside, so there's nothing to bring back.
fn is_nothing(why: &str) -> bool {
    why.to_lowercase().contains(NOTHING_KEPT)
}

/// The app opens everything again.
#[derive(Default)]
struct Opening {
    has_begun: bool,
}

impl Opening {
    /// `runs` is whether the app runs commands now. It doesn't meanwhile.
    fn is_over(&mut self, runs: bool, since: Duration) -> bool {
        self.has_begun |= !runs;
        since >= OPENS_IN || (runs && (self.has_begun || since >= STARTS_IN))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::{Value, json};

    use super::*;
    use crate::store::write_whole;

    #[test]
    fn it_waits_until_everything_is_open_again() {
        let over = |all: &[(bool, u64)]| {
            let mut opening = Opening::default();
            all.iter().map(|(runs, since)| opening.is_over(*runs, Duration::from_secs(*since))).collect::<Vec<_>>()
        };
        assert_eq!(over(&[(true, 0), (false, 1), (false, 20), (true, 21)]), [false, false, false, true]);
        // It was open already.
        assert_eq!(over(&[(true, 0), (true, 2), (true, 3)]), [false, false, true]);
        assert_eq!(over(&[(false, 0), (false, 119), (false, 120)]), [false, false, true]);
    }

    #[test]
    fn a_story_that_was_not_aside_is_fine() {
        assert!(is_nothing("Lantern couldn't bring your story back: There's no test run on."));
        assert!(!is_nothing("Lantern couldn't bring your story back: You're in the main menu."));
    }

    /// A made-up app with this program's own process id. It says this to each command, one after another: a problem, or nothing.
    fn answers(live: &Path, all: &'static [(&'static str, &'static str)]) -> thread::JoinHandle<()> {
        let pid = std::process::id();
        let (asked, own) = (live.join(format!("{pid}.run.json")), live.join(format!("{pid}.json")));
        thread::spawn(move || {
            for (command, problem) in all {
                while !asked.exists() {
                    thread::sleep(Duration::from_millis(5));
                }
                let file: Value = serde_json::from_slice(&fs::read(&asked).unwrap()).unwrap();
                fs::remove_file(&asked).unwrap();
                assert_eq!(file["command"], *command);
                let says = json!({ "runsCommands": ["story"], "ran": { "id": file["id"], "problem": problem } });
                write_whole(&own, says.to_string().as_bytes()).unwrap();
            }
        })
    }

    #[test]
    fn the_app_says_why_a_run_cant_start_and_why_the_story_isnt_back() {
        let live = tempfile::tempdir().unwrap();
        let its = Its { live: live.path(), pid: std::process::id(), name: "Lantern" };
        let app = answers(
            live.path(),
            &[
                ("story keep", ""),
                ("story keep", "You're in the main menu."),
                ("story back", "You're in the main menu."),
                ("story back", "There's no test run on."),
                ("story back", ""),
            ],
        );
        let (settings, leaves) = (Settings::default(), || false);
        assert!(its.keep().is_ok());
        let why = its.keep().unwrap_err().to_string();
        assert_eq!(why, "The run didn't start. Lantern couldn't keep your story safe: You're in the main menu.");
        let why = its.back(&settings, leaves).unwrap_err();
        assert_eq!(why, "Lantern couldn't bring your story back: You're in the main menu.");
        // There was nothing to bring back.
        assert_eq!(its.back(&settings, leaves), Ok(()));
        assert_eq!(its.back(&settings, leaves), Ok(()));
        app.join().unwrap();
    }
}
