//! A line over the app you're in, for a few seconds, when a command ends while you're elsewhere. During a test run it's there
//! the whole time, and says which step it is. It never takes the keyboard, and clicks go through it.

use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewWindowBuilder};

use crate::error::Result;
use crate::runs::{Run, State};
use crate::state::Dogear;
use crate::turns::lock;
use crate::{target, windows};

const LABEL: &str = "strip";
/// Tells it that it says something else now.
const SAYS: &str = "strip";
const SHOWN_FOR: Duration = Duration::from_secs(7);

/// The step that a test run is at.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
struct Step {
    /// Its number in the run, from 1. 0 once its steps are over.
    at: usize,
    of: usize,
    title: String,
    /// The app is bringing your story back.
    back: bool,
    /// It ended before its last step.
    cut: bool,
}

/// How a command ended, and at which step. Or where a test run is.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Told {
    #[serde(skip)]
    project: String,
    #[serde(skip)]
    name: String,
    #[serde(skip)]
    step: String,
    #[serde(skip)]
    number: u32,
    command: String,
    state: State,
    seconds: u64,
    /// What opens its step, or stops the test run. Empty if you have no shortcut for that.
    shortcut: String,
    #[serde(rename = "step", skip_serializing_if = "Option::is_none")]
    run: Option<Step>,
}

impl Told {
    pub fn new(project: &str, name: &str, run: &Run) -> Self {
        Self {
            project: project.to_string(),
            name: name.to_string(),
            step: run.step.clone(),
            number: run.number,
            command: run.command.clone(),
            state: run.state,
            seconds: run.seconds,
            ..Self::default()
        }
    }
}

/// What it says while it's there.
#[derive(Default)]
pub struct Strip(Mutex<Option<Told>>);

impl Strip {
    pub fn now(&self) -> Option<Told> {
        lock(&self.0).clone()
    }
}

/// Says it over the app in front. If one of Dogear's windows is there, you see it in that one.
pub fn tell(app: &AppHandle, told: Told) {
    let front = target::front();
    if front.as_ref().is_some_and(|front| front.pid == std::process::id()) || windows::note_showing(app) {
        return;
    }
    let dogear = app.state::<Dogear>();
    if dogear.alone.is_on() {
        return;
    }
    let plan = dogear.store.plan(&told.project, &told.name);
    let shortcut = plan.ok().filter(|plan| plan.is_live()).map(|_| dogear.settings().plan_shortcut);
    let told = Told { shortcut: shortcut.unwrap_or_default(), ..told };
    say_for_a_while(app, &dogear, told, front);
}

fn say_for_a_while(app: &AppHandle, dogear: &Dogear, told: Told, front: Option<target::Target>) {
    *lock(&dogear.strip.0) = Some(told.clone());
    let about = front.and_then(|front| target::place(front.hwnd));
    if show(app, about).is_err() {
        close(app);
        return;
    }
    thread::sleep(SHOWN_FOR);
    // Another command can have ended since.
    if dogear.strip.now().as_ref() == Some(&told) {
        close(app);
    }
}

/// A test run is at this step.
pub fn run_is_at(app: &AppHandle, (at, of): (usize, usize), title: &str) {
    run_says(app, Step { at, of, title: title.to_string(), ..Step::default() });
}

pub fn story_comes_back(app: &AppHandle) {
    run_says(app, Step { back: true, ..Step::default() });
}

/// The line stays where it came up first.
fn run_says(app: &AppHandle, step: Step) {
    let dogear = app.state::<Dogear>();
    let run = Some(step);
    let told = Told { state: State::Running, shortcut: dogear.settings().plan_shortcut, run, ..Told::default() };
    let was = lock(&dogear.strip.0).replace(told);
    if was.is_some_and(|was| was.run.is_some()) && app.get_webview_window(LABEL).is_some() {
        let _ = app.emit_to(LABEL, SAYS, ());
        return;
    }
    // Without it the run goes on all the same.
    let _ = show(app, target::front().and_then(|front| target::place(front.hwnd)));
}

/// It ended while you were in another app. `cut` if it didn't get to its last step.
pub fn run_is_over(app: &AppHandle, of: usize, cut: bool) {
    let dogear = app.state::<Dogear>();
    let run = Some(Step { of, cut, ..Step::default() });
    say_for_a_while(app, &dogear, Told { run, ..Told::default() }, target::front());
}

fn show(app: &AppHandle, about: Option<target::Edges>) -> Result<()> {
    if app.get_webview_window(LABEL).is_some() {
        close_window(app);
    }
    let config = app.config().app.windows.iter().find(|window| window.label == LABEL);
    let Some(config) = config else { return Ok(()) };
    let window = WebviewWindowBuilder::from_config(app, config)?.build()?;
    window.set_ignore_cursor_events(true)?;
    windows::put_in_corner(&window, about, (config.width, config.height))?;
    // Tauri's own way of showing a window takes the keyboard.
    target::show_quietly(window.hwnd()?.0 as isize);
    Ok(())
}

fn close_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.destroy();
    }
}

pub fn close(app: &AppHandle) {
    *lock(&app.state::<Dogear>().strip.0) = None;
    close_window(app);
}

/// The shortcut for the test plan was pressed while the line was there: goes to the step it's about. False if it wasn't.
pub fn go_there(app: &AppHandle) -> bool {
    let dogear = app.state::<Dogear>();
    let Some(told) = dogear.strip.now() else { return false };
    let _ = dogear.store.go_to_step(&told.project, &told.name, &told.step);
    close(app);
    true
}
