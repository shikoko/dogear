//! Runs a command of a test plan, or of a button on a page of the wiki, in the app you're testing, when you press its number
//! in the small box or click it in the notebook. The app says in its live file which commands it runs (told.rs), and Dogear
//! only asks it for those (ask.rs). Any other of a plan is copied, and you paste it in the app's own console. So is one that
//! the app says no to. A button of the wiki has several, so it stops there and says why.
//!
//! A command for a terminal is something else: Dogear runs that by itself (run_now.rs).

use tauri::{AppHandle, State};

use crate::ask::{self, RUN, SURE};
use crate::error::{Error, Result};
use crate::note_box;
use crate::run_line::hidden;
use crate::state::Dogear;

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
    let command = command.trim();
    if let Some(it) = hidden(command) {
        let words =
            format!("This command has a character that can't be seen (U+{:04X}), so it isn't run.", u32::from(it));
        return Err(Error::said(words));
    }
    let settings = dogear.settings();
    let name = settings.name_of(&project);
    let Some((live, pid)) = ask::first(&settings, &project, |app| app.runs(command))? else {
        let any = ask::first(&settings, &project, |app| !app.runs_commands.is_empty())?;
        return Ok(Some(match any {
            Some(_) => format!("{name} doesn't run \"{command}\" by itself."),
            None => format!("{name} can't run commands right now."),
        }));
    };
    // First, as it may do a part of it and then say that it couldn't.
    note_box::went_on(&app);
    let run = if sure.unwrap_or_default() { &SURE } else { &RUN };
    ask::ask(&live, pid, run, command.into(), name, &format!("run \"{command}\""))
}
