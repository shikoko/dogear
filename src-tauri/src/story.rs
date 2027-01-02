//! Your story in the app is put aside during a test run (story_kept.rs). If Dogear or the app was closed in the middle, it
//! still is. So the first time that Dogear sees an app, it asks whether that's so (`story is kept`), and offers to bring it
//! back. That only asks, and changes nothing.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::ask::{self, Answer, RUN};
use crate::error::{Error, Result};
use crate::plan_compare::is_right;
use crate::running::{self, Running};
use crate::state::{CHANGED, Dogear};
use crate::story_kept::Its;
use crate::test_run_steps::{BACK, KEEP};
use crate::turns::lock;
use crate::{target, told, windows};

const IS_KEPT: &str = "story is kept";
/// How often it looks for an app that it hasn't asked yet.
const MEETS_EVERY: Duration = Duration::from_secs(2);
/// An app that can't say is asked this many times, and each time it has twice as long as before.
const MOST_TRIES: u32 = 9;

/// What Dogear knows about the stories of the apps that are running, by their process ids.
#[derive(Default)]
pub struct Stories(Mutex<BTreeMap<u32, Story>>);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Story {
    /// It was asked this many times and couldn't say. That's when it's asked again.
    Asked(u32, Instant),
    Fine,
    /// It's aside, and no run is going on.
    Aside(Aside),
}

/// A story that can be brought back.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Aside {
    project: String,
    /// Why it isn't back yet, if Dogear tried.
    why: String,
}

impl Stories {
    /// The ones that can be brought back.
    pub fn aside(&self) -> Vec<Aside> {
        let all = lock(&self.0);
        all.values().filter_map(|it| if let Story::Aside(aside) = it { Some(aside.clone()) } else { None }).collect()
    }

    /// After a run, or when you pressed the button: it's back, or this is why not.
    pub fn came_back(&self, pid: u32, project: &str, came: std::result::Result<(), String>) {
        let aside = |why| Story::Aside(Aside { project: project.into(), why });
        self.is(pid, came.map_or_else(aside, |()| Story::Fine));
    }

    /// The app is asked again. It couldn't say, or it couldn't do it.
    pub fn look_again(&self, pid: u32) {
        lock(&self.0).remove(&pid);
    }

    fn is(&self, pid: u32, story: Story) {
        lock(&self.0).insert(pid, story);
    }

    /// Which of these to ask now. The ones that were closed are forgotten, so one that opens again is asked again.
    fn to_ask(&self, apps: Vec<(u32, Running)>, is_open: impl Fn(u32) -> bool, now: Instant) -> Vec<(u32, Running)> {
        let mut all = lock(&self.0);
        all.retain(|pid, _| is_open(*pid));
        let is_due = |pid: &u32| match all.get(pid) {
            None => true,
            Some(Story::Asked(times, next)) => *times < MOST_TRIES && now >= *next,
            Some(_) => false,
        };
        apps.into_iter().filter(|(pid, app)| app.runs(KEEP) && is_due(pid)).collect()
    }

    fn leave(&self, project: &str) {
        let is_its = |story: &Story| matches!(story, Story::Aside(aside) if aside.project == project);
        lock(&self.0).values_mut().filter(|story| is_its(story)).for_each(|story| *story = Story::Fine);
    }

    fn couldnt_say(&self, pid: u32, now: Instant) {
        let mut all = lock(&self.0);
        let times = if let Some(Story::Asked(times, _)) = all.get(&pid) { *times } else { 0 };
        all.insert(pid, Story::Asked(times + 1, now + MEETS_EVERY * 2_u32.pow(times)));
    }
}

/// Asks every app that has a story, the first time it's there.
pub fn watch(app: AppHandle) {
    thread::spawn(move || {
        loop {
            thread::sleep(MEETS_EVERY);
            let dogear = app.state::<Dogear>();
            // During a run it has to be aside.
            if dogear.alone.is_on() {
                continue;
            }
            let settings = dogear.settings();
            let Some(live) = told::live_folder() else { continue };
            let before = dogear.stories.aside();
            let apps = running::said_in(&live, &settings, target::program);
            for (pid, its) in dogear.stories.to_ask(apps, |pid| target::program(pid).is_some(), Instant::now()) {
                meet(&app, &dogear, &live, (pid, &its.project), settings.name_of(&its.project));
            }
            if dogear.stories.aside() != before {
                let _ = app.emit(CHANGED, ());
            }
        }
    });
}

fn meet(app: &AppHandle, dogear: &Dogear, live: &Path, (pid, project): (u32, &str), name: &str) {
    let answer = ask::answer(live, pid, &RUN, IS_KEPT.into(), name, "say whether your story is aside");
    if dogear.alone.is_on() {
        // A run has begun since, so it's right that it's aside.
        return;
    }
    match answer {
        Ok(Answer::Did(Some(said))) if is_right("yes", &said) => {
            dogear.stories.came_back(pid, project, Err(String::new()));
            windows::show_notebook(app);
        }
        Ok(Answer::Did(_)) => dogear.stories.is(pid, Story::Fine),
        Ok(Answer::No(_)) | Err(_) => dogear.stories.couldnt_say(pid, Instant::now()),
    }
}

/// You pressed the button that brings it back, after a run that was cut off.
#[tauri::command(async)]
pub fn bring_story_back(app: AppHandle, dogear: State<'_, Dogear>, project: String) -> Result<()> {
    if dogear.alone.is_on() {
        return Err(Error::said("A test run is going on. Your story comes back once it's over."));
    }
    let settings = dogear.settings();
    let name = settings.name_of(&project);
    let Some((live, pid)) = ask::first(&settings, &project, |app| app.runs(BACK))? else {
        return Err(Error::said(format!("{name} can't run commands right now. Try it again in a moment.")));
    };
    let came = Its { live: &live, pid, name }.back(&settings, || true);
    dogear.stories.came_back(pid, &project, came);
    let _ = app.emit(CHANGED, ());
    Ok(())
}

/// You don't want it back now. Dogear offers it again the next time it starts.
#[tauri::command(async)]
pub fn leave_story(app: AppHandle, dogear: State<'_, Dogear>, project: String) {
    dogear.stories.leave(&project);
    let _ = app.emit(CHANGED, ());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(pid: u32, commands: &[&str]) -> (u32, Running) {
        let runs_commands = commands.iter().map(ToString::to_string).collect();
        (pid, Running { project: "Town".into(), runs_commands, ..Running::default() })
    }

    #[test]
    fn an_app_with_a_story_is_asked_once() {
        let stories = Stories::default();
        let now = Instant::now();
        let all = || vec![app(1, &["day", "story"]), app(2, &["day"]), app(3, &["Story"])];
        let asks = |apps, open: &[u32]| {
            stories.to_ask(apps, |pid| open.contains(&pid), now).into_iter().map(|(pid, _)| pid).collect::<Vec<_>>()
        };
        assert_eq!(asks(all(), &[1, 2, 3]), [1, 3]);
        stories.is(1, Story::Fine);
        stories.came_back(3, "Town", Err("It's loading.".into()));
        let aside = Aside { project: "Town".into(), why: "It's loading.".into() };
        assert_eq!((asks(all(), &[1, 2, 3]), stories.aside()), (vec![], vec![aside]));
        // While they load they say nothing about their commands, or nothing at all.
        assert_eq!(asks(vec![app(1, &[])], &[1, 2, 3]), [0; 0]);
        assert_eq!((asks(all(), &[1, 2, 3]), stories.aside().len()), (vec![], 1));
        // One was closed and opened again. The other one has to be looked at again.
        assert_eq!(asks(vec![app(1, &["story"])], &[1]), [0; 0]);
        assert!(stories.aside().is_empty());
        stories.look_again(1);
        assert_eq!(asks(all(), &[1, 2, 3]), [1, 3]);
    }

    #[test]
    fn a_story_that_you_leave_is_not_offered_again() {
        let stories = Stories::default();
        stories.came_back(1, "Town", Err(String::new()));
        stories.came_back(2, "Farm", Err(String::new()));
        stories.leave("Town");
        assert_eq!(stories.aside().iter().map(|it| it.project.as_str()).collect::<Vec<_>>(), ["Farm"]);
        stories.came_back(2, "Farm", Ok(()));
        assert!(stories.aside().is_empty());
        assert!(stories.to_ask(vec![app(1, &["story"]), app(2, &["story"])], |_| true, Instant::now()).is_empty());
    }

    #[test]
    fn an_app_that_cant_say_is_asked_less_and_less() {
        let stories = Stories::default();
        let mut now = Instant::now();
        let asks = |now| !stories.to_ask(vec![app(1, &["story"])], |_| true, now).is_empty();
        let mut waits = Vec::new();
        for _ in 0..MOST_TRIES {
            assert!(asks(now));
            stories.couldnt_say(1, now);
            let since = now;
            while !asks(now) && now - since < Duration::from_secs(3600) {
                now += Duration::from_secs(1);
            }
            waits.push((now - since).as_secs());
        }
        assert_eq!(waits, [2, 4, 8, 16, 32, 64, 128, 256, 3600]);
    }
}
