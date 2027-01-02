//! A test run: Dogear goes through the steps of a test plan by itself in the running app, and films each. You press the
//! button once you've seen every command, and nothing else can start one: an AI can't, and there's no MCP tool for it. It
//! only gives the app's own commands and places, and never one for a terminal. It answers no step: that's yours. Your story
//! is put aside before it starts, and comes back at the end (story_kept.rs).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use chrono::Local;
use tauri::{AppHandle, State};

use crate::ask;
use crate::error::{Error, Result};
use crate::plan::Step;
use crate::plan_lock;
use crate::printed::{Line, lines_of};
use crate::run_in_app::{AtStep, InApp};
use crate::run_line::hidden;
use crate::run_shows::Shows;
use crate::running::{self, Running};
use crate::says_error::says_error;
use crate::state::Dogear;
use crate::story_kept::{Its, NOT_KEPT};
use crate::target::{self, Target};
use crate::test_run::Starts;
use crate::test_run_steps::{BACK, KEEP, Task, done_by, is_for_the_story, tasks};
use crate::there::{has_numbers, usual_window};
use crate::turns::lock;

const LOOK_EVERY: Duration = Duration::from_millis(50);
/// How long Dogear waits for it to end when you quit. Your story is given back in it, too.
const QUITTING: Duration = Duration::from_secs(8);
/// How many lines of the log you get at once, and how many of them are before the first error.
const PAGE: usize = 2000;
const BEFORE_AN_ERROR: usize = 200;

/// The run that's going on, if there is one.
#[derive(Default)]
pub struct Alone(Mutex<Option<Arc<Going>>>);

pub struct Going {
    pub project: String,
    pub name: String,
    /// You stopped it.
    pub stop: AtomicBool,
    /// Dogear closes, so there's no time to see the app open again.
    pub leaves: AtomicBool,
}

impl Alone {
    pub fn is_on(&self) -> bool {
        lock(&self.0).is_some()
    }

    pub fn is_of(&self, project: &str, name: &str) -> bool {
        lock(&self.0).as_ref().is_some_and(|going| going.project == project && going.name == name)
    }

    /// False if there's nothing to stop.
    pub fn stop(&self) -> bool {
        let going = lock(&self.0);
        going.iter().for_each(|going| going.stop.store(true, Ordering::Release));
        going.is_some()
    }

    pub fn is_over(&self) {
        *lock(&self.0) = None;
    }

    /// Before Dogear closes.
    pub fn stop_and_wait(&self) {
        let asked = Instant::now();
        lock(&self.0).iter().for_each(|going| going.leaves.store(true, Ordering::Release));
        while self.stop() && asked.elapsed() < QUITTING {
            thread::sleep(LOOK_EVERY);
        }
    }
}

/// What a step gives to the app.
pub struct Todo {
    pub key: String,
    pub title: String,
    pub tasks: Vec<Task>,
    /// The commands that the app doesn't run.
    pub left: Vec<String>,
    /// The question that you said yes to. Empty if it has none.
    pub sure: String,
}

/// The app does this by itself. lib/testRun.ts says the same, so that you see it before you start.
pub fn does(app: &Running, task: &Task) -> bool {
    let takes = |command: &String| app.takes_you_there && has_numbers(command);
    task.command().is_some_and(|command| {
        !is_for_the_story(command) && (app.runs(command) || (matches!(task, Task::Go(_)) && takes(command)))
    })
}

/// You pressed the button, for the whole plan or for one step. `seen` is every command and place that was on the page
/// then, in order, and before the ones of a step the question that you said yes to. The ones for your story are round them,
/// or first that the app has none. A plan that changed since has to be looked at again, and so has an app that runs something
/// else. `in_box`: you pressed it in the small box over the app, so that's where you see that it's over.
#[tauri::command(async)]
pub fn start_test_run(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    step: Option<String>,
    seen: Vec<String>,
    in_box: bool,
) -> Result<()> {
    let settings = dogear.settings();
    if settings.paused {
        return Err(Error::said("Recording is paused, so Dogear can't film anything. Turn it on again first."));
    }
    let plan = dogear.store.plan(&project, &name)?;
    plan_lock::not_taken(&plan)?;
    let its_name = settings.name_of(&project).to_string();
    let can = |app: &Running| app.takes_you_there || !app.runs_commands.is_empty();
    let Some((live, pid, app_now)) = ask::first_now(&settings, &project, can)? else {
        return Err(Error::said(format!("{its_name} can't run commands right now.")));
    };
    let mut chosen = plan.steps_alone().0;
    chosen.retain(|it| step.as_ref().is_none_or(|step| *step == it.key));
    let keeps = app_now.runs(KEEP);
    let steps = todo(&chosen, |task| does(&app_now, task), round_the_story(keeps, &seen).ok_or_else(has_changed)?)?;
    let window = window_of(pid, &usual_window(&dogear, &project))
        .ok_or_else(|| Error::said(format!("{its_name} has no window to film.")))?;
    let going = {
        let mut now = lock(&dogear.alone.0);
        if now.is_some() {
            return Err(Error::said("A test run is going on already. Stop it, or wait until it ends."));
        }
        let going = Arc::new(Going { project, name, stop: AtomicBool::new(false), leaves: AtomicBool::new(false) });
        *now = Some(going.clone());
        going
    };
    // First of all: the films of the last run are still there if it can't start.
    let its = Its { live: &live, pid, name: &its_name };
    if keeps && let Err(why) = its.keep() {
        dogear.stories.look_again(pid);
        dogear.alone.is_over();
        return Err(why);
    }
    let of = steps.iter().map(|step| step.key.clone()).collect();
    let starts = Starts { of, part: step.is_some(), version: running::version(&settings, &going.project) };
    match dogear.store.begin_test_run(&going.project, &going.name, starts, Local::now()) {
        Ok(folder) => {
            let at = AtStep::default();
            let shows = Shows { app: app.clone(), pid, in_box };
            let run = InApp { app: app.clone(), going, name: its_name, live, pid, window, keeps, shows, folder, at };
            thread::spawn(move || run.go(&steps));
            Ok(())
        }
        Err(problem) => {
            if keeps {
                dogear.stories.came_back(pid, &going.project, its.back(&settings, || false));
            }
            dogear.alone.is_over();
            Err(problem)
        }
    }
}

#[tauri::command(async)]
pub fn stop_test_run(dogear: State<'_, Dogear>) {
    dogear.alone.stop();
}

/// What the app wrote in its log during a step of the last run: up to 2,000 lines, from a few before the first error.
#[tauri::command(async)]
pub fn printed_in_run(dogear: State<'_, Dogear>, project: String, name: String, step: String) -> Result<Vec<Line>> {
    let run = dogear.store.plan(&project, &name)?.run.unwrap_or_default();
    let ran = run.steps.iter().find(|ran| ran.step == step && !ran.printed.is_empty());
    let ran = ran.ok_or_else(|| Error::said("That isn't there any more."))?;
    let from = ran.errors.first().map_or(1, |error| error.number.saturating_sub(BEFORE_AN_ERROR).max(1));
    let lines = lines_of(&run.folder.join(&ran.printed), from, PAGE)?.into_iter().enumerate();
    Ok(lines.map(|(at, text)| Line { number: from + at, error: says_error(&text), text }).collect())
}

fn has_changed() -> Error {
    Error::said("What the run would do has changed. Look at it again before you start it.")
}

/// What you saw between the two commands for your story. If the app has none, you said yes to that first.
fn round_the_story(keeps: bool, seen: &[String]) -> Option<&[String]> {
    match seen {
        [first, all @ .., last] if keeps && first == KEEP && last == BACK => Some(all),
        [first, all @ ..] if !keeps && first == NOT_KEPT => Some(all),
        _ => None,
    }
}

fn todo(steps: &[&Step], does: impl Fn(&Task) -> bool, seen: &[String]) -> Result<Vec<Todo>> {
    let title = |step: &Step| Some(step.title.clone()).filter(|it| !it.is_empty()).unwrap_or(step.in_words(", "));
    let todo = |step: &&Step| {
        let (tasks, left) = done_by(tasks(step), &does);
        Todo { key: step.key.clone(), title: title(step).replace('`', ""), tasks, left, sure: step.sure.clone() }
    };
    let all: Vec<_> = steps.iter().map(todo).filter(|step| !step.tasks.is_empty()).collect();
    let question = |step: &Todo| Some(step.sure.clone()).filter(|it| !it.is_empty());
    let shown = all.iter().flat_map(|step| question(step).into_iter().chain(step.tasks.iter().filter_map(Task::seen)));
    let commands: Vec<_> = all.iter().flat_map(|step| &step.tasks).filter_map(Task::command).collect();
    if commands.is_empty() {
        return Err(Error::said("There's nothing in these steps that Dogear can do by itself."));
    }
    if let Some(it) = commands.iter().find_map(|command| hidden(command)) {
        let words = format!("A command has a character that can't be seen (U+{:04X}), so none are run.", u32::from(it));
        return Err(Error::said(words));
    }
    if !shown.eq(seen.iter().cloned()) {
        return Err(has_changed());
    }
    Ok(all)
}

/// The app's window with this title, or its largest.
fn window_of(pid: u32, title: &str) -> Option<Target> {
    let hwnd = target::window_of(pid, title)?;
    target::open_apps().into_iter().find(|window| window.hwnd == hwnd)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::read;

    #[test]
    fn only_what_you_saw_is_run() {
        let plan = read(
            "# Rain\n\n- Rain [id: rain]\n  There: `go baker`\n  Do: `weather rain`\n- Look up\n- Bread\n  Check: `bag`: 1\n",
        );
        let steps: Vec<_> = plan.steps().filter(|step| !tasks(step).is_empty()).collect();
        let seen = ["go baker", "weather rain", "bag"].map(str::to_string);
        let all = todo(&steps, |_| true, &seen).unwrap();
        assert_eq!(all.iter().map(|step| step.title.as_str()).collect::<Vec<_>>(), ["Rain", "Bread"]);
        let why = |seen: &[String]| todo(&steps, |_| true, seen).err().unwrap().to_string();
        assert!(why(&seen[..2]).starts_with("What the run would do has changed."));
        assert!(
            why(&["go baker", "weather snow", "bag"].map(str::to_string))
                .starts_with("What the run would do has changed.")
        );
        assert!(todo(&[], |_| true, &[]).err().unwrap().to_string().starts_with("There's nothing"));
        let odd = read("# Rain\n\n- Rain\n  Do: `weather\u{200b} rain`\n");
        let steps: Vec<_> = odd.steps().collect();
        assert!(todo(&steps, |_| true, &["weather\u{200b} rain".into()]).err().unwrap().to_string().contains("U+200B"));
    }

    #[test]
    fn a_question_has_to_be_answered_before_anything_starts() {
        let plan = read(
            "# Bread\n\n- Start over [id: over]\n  Sure: This starts the quest over. Is that fine?\n  Do: `quest bread`\n  Repeat: \
             `bread buy`, 3 times\n- Look\n  Write down: `bag`\n",
        );
        let steps: Vec<_> = plan.steps().collect();
        let of = |seen: &[&str]| todo(&steps, |_| true, &seen.iter().map(ToString::to_string).collect::<Vec<_>>());
        let question = "This starts the quest over. Is that fine?";
        let all = of(&[question, "quest bread", "bread buy (3 times)", "bag"]).unwrap();
        assert_eq!(all.iter().map(|step| step.sure.as_str()).collect::<Vec<_>>(), [question, ""]);
        assert!(of(&["quest bread", "bread buy (3 times)", "bag"]).is_err());
        assert!(of(&[question, "quest bread", "bread buy (30 times)", "bag"]).is_err());
    }

    #[test]
    fn you_see_that_your_story_is_kept_or_that_it_is_not() {
        let round = |keeps, seen: &[&str]| {
            let seen: Vec<_> = seen.iter().map(ToString::to_string).collect();
            round_the_story(keeps, &seen).map(<[String]>::to_vec)
        };
        assert_eq!(round(true, &["story keep", "day", "story back"]), Some(vec!["day".into()]));
        assert_eq!(round(false, &[NOT_KEPT, "day"]), Some(vec!["day".into()]));
        for (keeps, seen) in [
            (true, &["day"][..]),
            (true, &["story keep", "day"]),
            (true, &[NOT_KEPT, "day"]),
            (false, &["story keep", "day", "story back"]),
            (false, &["day"]),
            (false, &[]),
        ] {
            assert_eq!(round(keeps, seen), None, "{keeps} {seen:?}");
        }
        // A plan can't have them.
        let app = Running { runs_commands: vec!["story".into()], ..Running::default() };
        let gives = |command: &str| does(&app, &Task::Give(command.into()));
        assert!(gives("story is kept") && !gives("story keep") && !gives("story back"));
    }

    #[test]
    fn what_the_app_does_not_run_is_not_asked_for() {
        let plan = read(
            "# Rain\n\n- Rain [id: rain]\n  There: `go 1 2 3`\n  Do: `fps on`\n  Do: `Weather rain`\n- Numbers\n  Do: `fps on`\n",
        );
        let steps: Vec<_> = plan.steps().collect();
        let mut app = Running { takes_you_there: true, runs_commands: vec!["weather".into()], ..Running::default() };
        let of = |app: &Running, seen: &[&str]| {
            let seen: Vec<_> = seen.iter().map(ToString::to_string).collect();
            todo(&steps, |task| does(app, task), &seen)
        };
        let all = of(&app, &["go 1 2 3", "Weather rain"]).unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].left, ["fps on"]);
        app.takes_you_there = false;
        assert!(of(&app, &["go 1 2 3", "Weather rain"]).is_err());
        assert_eq!(of(&app, &["Weather rain"]).unwrap()[0].left, ["go 1 2 3", "fps on"]);
        app.runs_commands.clear();
        assert!(of(&app, &[]).err().unwrap().to_string().starts_with("There's nothing"));
    }

    #[test]
    fn one_goes_on_at_a_time() {
        let alone = Alone::default();
        assert!(!alone.stop() && !alone.is_on());
        let [stop, leaves] = [false, false].map(AtomicBool::new);
        let going = Going { project: "Town".into(), name: "rain".into(), stop, leaves };
        *lock(&alone.0) = Some(Arc::new(going));
        assert!(alone.is_on() && alone.is_of("Town", "rain") && !alone.is_of("Town", "snow"));
        assert!(alone.stop());
        assert!(lock(&alone.0).as_ref().unwrap().stop.load(Ordering::Acquire));
    }
}
