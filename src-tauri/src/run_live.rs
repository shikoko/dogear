//! What a test run is doing right now, for the windows that show it while it goes on: what it gave to the app at this step,
//! what it's at, and how long a wait still takes. It's never written down, and the run never waits for it.

use std::sync::Mutex;
use std::time::Duration;

use chrono::{Local, SecondsFormat, TimeDelta};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::state::Dogear;
use crate::test_run::{RanCommand, RanStep};
use crate::test_run_steps::Task;
use crate::turns::lock;

/// Tells the windows that it's at something else now.
const LIVE: &str = "run-live";

/// The step that it's at, and how far it is there.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Live {
    pub project: String,
    pub name: String,
    /// The step's key.
    pub step: String,
    /// What came of what it gave to the app there so far, in order.
    commands: Vec<RanCommand>,
    /// What it's at, from 1, and how many things it does there. 0 before the first.
    at: usize,
    of: usize,
    /// How many of its waits are over.
    waited: usize,
    /// None between two things.
    now: Option<Doing>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
struct Doing {
    /// Empty for a wait.
    command: String,
    place: bool,
    /// When a wait is over, or when it gives up asking.
    until: Option<String>,
}

impl Live {
    pub fn of((project, name): (&str, &str), step: &str, tasks: &[Task]) -> Self {
        let [project, name, step] = [project, name, step].map(str::to_string);
        Self { project, name, step, of: tasks.iter().filter(|task| counts(task)).count(), ..Self::default() }
    }

    /// It's at this now, or has just done what it was at.
    fn goes_to(&mut self, task: Option<&Task>, ran: &RanStep) {
        self.waited += usize::from(self.now.take().is_some_and(|last| last.command.is_empty()));
        self.commands.clone_from(&ran.commands);
        let Some(task) = task else { return };
        self.at += 1;
        let in_time = |long: Duration| {
            let over = Local::now() + TimeDelta::from_std(long).unwrap_or_default();
            over.to_rfc3339_opts(SecondsFormat::Millis, false)
        };
        let until = match task {
            Task::Wait(long) | Task::Until { most: long, .. } => Some(in_time(*long)),
            _ => None,
        };
        let command = task.command().cloned().unwrap_or_default();
        self.now = Some(Doing { command, place: matches!(task, Task::Go(_)), until });
    }
}

/// A look at what there is to see is a moment of its own, and not something it does.
pub fn counts(task: &Task) -> bool {
    !matches!(task, Task::Look)
}

#[derive(Default)]
pub struct Lives(Mutex<Option<Live>>);

impl Lives {
    /// Another step, or none any more.
    pub fn is(&self, app: &AppHandle, live: Option<Live>) {
        *lock(&self.0) = live;
        let _ = app.emit(LIVE, ());
    }

    pub fn goes_to(&self, app: &AppHandle, task: Option<&Task>, ran: &RanStep) {
        lock(&self.0).iter_mut().for_each(|live| live.goes_to(task, ran));
        let _ = app.emit(LIVE, ());
    }
}

#[tauri::command(async)]
pub fn run_live(dogear: State<'_, Dogear>) -> Option<Live> {
    lock(&dogear.live.0).clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_what_is_done_and_what_goes_on() {
        let tasks = [
            Task::Go("go baker".into()),
            Task::Look,
            Task::Wait(Duration::from_secs(60)),
            Task::Until { command: "door is open".into(), most: Duration::from_secs(10) },
        ];
        let mut live = Live::of(("Town", "rain"), "baker", &tasks);
        assert_eq!((live.at, live.of, live.step.as_str()), (0, 3, "baker"));
        let mut ran = RanStep::default();
        live.goes_to(Some(&tasks[0]), &ran);
        let now = live.now.clone().unwrap();
        assert!(now.place && now.command == "go baker" && now.until.is_none());
        ran.commands.push(RanCommand { command: "go baker".into(), place: true, ..RanCommand::default() });
        live.goes_to(None, &ran);
        assert_eq!((live.at, live.waited, live.commands.len(), live.now.clone()), (1, 0, 1, None));
        live.goes_to(Some(&tasks[2]), &ran);
        let now = live.now.clone().unwrap();
        let left =
            chrono::DateTime::parse_from_rfc3339(&now.until.unwrap()).unwrap().signed_duration_since(Local::now());
        assert!(now.command.is_empty() && (58..=60).contains(&left.num_seconds()), "{left}");
        live.goes_to(Some(&tasks[3]), &ran);
        assert_eq!((live.at, live.waited), (3, 1));
        assert!(live.now.unwrap().until.is_some());
    }
}
