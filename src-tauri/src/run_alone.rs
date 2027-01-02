//! A test run: Dogear goes through the steps of a test plan by itself in the running app, and films each. You press the
//! button once you've seen every command, and nothing else can start one: an AI can't, and there's no MCP tool for it. It
//! only gives the app's own commands and places, and never one for a terminal. It answers no step: that's yours.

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
use crate::run_in_app::InApp;
use crate::run_line::hidden;
use crate::running::{self, Running};
use crate::says_error::says_error;
use crate::state::Dogear;
use crate::target::{self, Target};
use crate::test_run_steps::{Task, tasks};
use crate::there::usual_window;
use crate::turns::lock;

const LOOK_EVERY: Duration = Duration::from_millis(50);
/// How long Dogear waits for it to end when you quit.
const QUITTING: Duration = Duration::from_secs(3);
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
}

pub fn command_of(task: &Task) -> Option<&String> {
    match task {
        Task::Give(command) | Task::Go(command) | Task::Check { command, .. } => Some(command),
        Task::Wait(_) | Task::Look => None,
    }
}

/// You pressed the button. `seen` is every command and place that was on the page then, in order: a plan that changed
/// since has to be looked at again.
#[tauri::command(async)]
pub fn start_test_run(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    seen: Vec<String>,
) -> Result<()> {
    let settings = dogear.settings();
    if settings.paused {
        return Err(Error::said("Recording is paused, so Dogear can't film anything. Turn it on again first."));
    }
    let plan = dogear.store.plan(&project, &name)?;
    plan_lock::not_taken(&plan)?;
    let steps = todo(&plan.steps_alone().0, &seen)?;
    let its_name = settings.name_of(&project).to_string();
    let can = |app: &Running| app.takes_you_there || !app.runs_commands.is_empty();
    let Some((live, pid)) = ask::first(&settings, &project, can)? else {
        return Err(Error::said(format!("{its_name} can't run commands right now.")));
    };
    let window = window_of(pid, &usual_window(&dogear, &project))
        .ok_or_else(|| Error::said(format!("{its_name} has no window to film.")))?;
    let going = {
        let mut now = lock(&dogear.alone.0);
        if now.is_some() {
            return Err(Error::said("A test run is going on already. Stop it, or wait until it ends."));
        }
        let going = Arc::new(Going { project, name, stop: AtomicBool::new(false) });
        *now = Some(going.clone());
        going
    };
    let version = running::version(&settings, &going.project);
    match dogear.store.begin_test_run(&going.project, &going.name, &version, Local::now()) {
        Ok(folder) => {
            let run = InApp { app: app.clone(), going, name: its_name, live, pid, window, folder };
            thread::spawn(move || run.go(&steps));
            Ok(())
        }
        Err(problem) => {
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

fn todo(steps: &[&Step], seen: &[String]) -> Result<Vec<Todo>> {
    let title = |step: &Step| Some(step.title.clone()).filter(|it| !it.is_empty()).unwrap_or(step.in_words(", "));
    let todo = |step: &&Step| Todo { key: step.key.clone(), title: title(step).replace('`', ""), tasks: tasks(step) };
    let all: Vec<_> = steps.iter().map(todo).collect();
    let commands: Vec<_> = all.iter().flat_map(|step| &step.tasks).filter_map(command_of).collect();
    if commands.is_empty() {
        return Err(Error::said("There's nothing in these steps that Dogear can do by itself."));
    }
    if let Some(it) = commands.iter().find_map(|command| hidden(command)) {
        let words = format!("A command has a character that can't be seen (U+{:04X}), so none are run.", u32::from(it));
        return Err(Error::said(words));
    }
    if !commands.into_iter().eq(seen) {
        return Err(Error::said("The plan changed. Look at what the run does again before you start it."));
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
        let all = todo(&steps, &seen).unwrap();
        assert_eq!(all.iter().map(|step| step.title.as_str()).collect::<Vec<_>>(), ["Rain", "Bread"]);
        let why = |seen: &[String]| todo(&steps, seen).err().unwrap().to_string();
        assert!(why(&seen[..2]).starts_with("The plan changed."));
        assert!(why(&["go baker", "weather snow", "bag"].map(str::to_string)).starts_with("The plan changed."));
        assert!(todo(&[], &[]).err().unwrap().to_string().starts_with("There's nothing"));
        let odd = read("# Rain\n\n- Rain\n  Do: `weather\u{200b} rain`\n");
        let steps: Vec<_> = odd.steps().collect();
        assert!(todo(&steps, &["weather\u{200b} rain".into()]).err().unwrap().to_string().contains("U+200B"));
    }

    #[test]
    fn one_goes_on_at_a_time() {
        let alone = Alone::default();
        assert!(!alone.stop() && !alone.is_on());
        let going = Going { project: "Town".into(), name: "rain".into(), stop: AtomicBool::new(false) };
        *lock(&alone.0) = Some(Arc::new(going));
        assert!(alone.is_on() && alone.is_of("Town", "rain") && !alone.is_of("Town", "snow"));
        assert!(alone.stop());
        assert!(lock(&alone.0).as_ref().unwrap().stop.load(Ordering::Acquire));
    }
}
