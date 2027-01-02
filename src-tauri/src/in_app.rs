//! Runs a command of a test plan, or of a button on a page of the wiki, in the app you're testing, when you press its number
//! in the small box or click it in the notebook. The app says in its live file which commands it runs (told.rs), and Dogear
//! only asks it for those (ask.rs). Any other of a plan is copied, and you paste it in the app's own console. So is one that
//! the app says no to. A button of the wiki has several, so it stops there and says why.
//!
//! A command for a terminal is something else: Dogear runs that by itself (run_now.rs).

use chrono::Local;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

use crate::ask::{self, Answer, RUN, SURE};
use crate::error::{Error, Result};
use crate::note_box;
use crate::plan_compare::is_right;
use crate::plan_lock;
use crate::plan_page::changed;
use crate::run_line::hidden;
use crate::state::Dogear;

/// How a step's `Check:` went (plan_compare.rs).
#[derive(Default, Serialize)]
pub struct Compared {
    /// Why the app couldn't run it, and then there's nothing to compare.
    refused: Option<String>,
    said: String,
    right: bool,
}

/// The step of a test plan that it's for. What came of it is kept there.
#[derive(Deserialize)]
pub struct AtStep {
    plan: String,
    step: String,
}

/// The command is the one that was on the screen when you pressed it, or that the button you pressed has. With `sure` you said
/// yes to its question. If the app says no, this is why.
#[tauri::command(async)]
pub fn run_in_app(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    command: String,
    sure: Option<bool>,
) -> Result<Option<String>> {
    Ok(match asked(&app, &dogear, &project, command.trim(), sure.unwrap_or_default())? {
        Answer::Did(_) => None,
        Answer::No(why) => Some(why),
    })
}

/// Runs the command of a `Check:`, and compares what the app says with what it should say. `at` is none on a page of the wiki
/// and at a test case, where nothing is kept.
#[tauri::command(async)]
pub fn check_in_app(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    command: String,
    should: String,
    at: Option<AtStep>,
) -> Result<Compared> {
    let command = command.trim();
    let said = match asked(&app, &dogear, &project, command, false)? {
        Answer::Did(Some(said)) => said,
        Answer::Did(None) => {
            let name = dogear.settings().name_of(&project).to_string();
            return Err(Error::said(format!("{name} ran \"{command}\", but it didn't say what came of it.")));
        }
        Answer::No(why) => return Ok(Compared { refused: Some(why), ..Compared::default() }),
    };
    let right = match at {
        Some(AtStep { plan, step }) => {
            plan_lock::hold(&app, &dogear, &project, &plan)?;
            let right = dogear.store.keep_checked(&project, &plan, (&step, command, &should), &said, Local::now())?;
            changed(&app)?;
            right
        }
        None => is_right(&should, &said),
    };
    Ok(Compared { refused: None, said, right })
}

/// Has the project's app run it, and gives what it said.
fn asked(app: &AppHandle, dogear: &State<'_, Dogear>, project: &str, command: &str, sure: bool) -> Result<Answer> {
    if let Some(it) = hidden(command) {
        let words =
            format!("This command has a character that can't be seen (U+{:04X}), so it isn't run.", u32::from(it));
        return Err(Error::said(words));
    }
    let settings = dogear.settings();
    let name = settings.name_of(project);
    let Some((live, pid)) = ask::first(&settings, project, |app| app.runs(command))? else {
        let any = ask::first(&settings, project, |app| !app.runs_commands.is_empty())?;
        return Ok(Answer::No(match any {
            Some(_) => format!("{name} doesn't run \"{command}\" by itself."),
            None => format!("{name} can't run commands right now."),
        }));
    };
    // First, as it may do a part of it and then say that it couldn't.
    note_box::went_on(app);
    let run = if sure { &SURE } else { &RUN };
    ask::answer(&live, pid, run, command.into(), name, &format!("run \"{command}\""))
}
