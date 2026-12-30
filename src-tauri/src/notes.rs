//! What the notebook does with the notes, and noticing when Claude changes one.

use std::thread;
use std::time::{Duration, Instant};

use chrono::Local;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::error::{Error, Result};
use crate::fixed::Fixed;
use crate::plan_lock::note_not_taken;
use crate::running;
use crate::shortcut;
use crate::state::{CHANGED, Dogear};
use crate::step_box;
use crate::store::Listed;
use crate::turns::lock;
use crate::windows;

const LOOK_EVERY: Duration = Duration::from_millis(1500);

/// How often it looks for videos and notes that aren't needed any more.
const TIDY_EVERY: Duration = Duration::from_secs(60 * 60);

/// While the notebook is showing, tells it when a note changed, as Claude edits the files, or when an
/// app says it's another version. Tidies up now and then, too.
pub fn watch(app: AppHandle) {
    thread::spawn(move || {
        let mut tidied: Option<Instant> = None;
        loop {
            if tidied.is_none_or(|at| at.elapsed() >= TIDY_EVERY) {
                let dogear = app.state::<Dogear>();
                dogear.store.bin_old_videos(Local::now());
                // Also counts the notes that were fixed before Dogear did, or are deleted without it.
                let _ = dogear.store.bin_old_notes(Local::now());
                dogear.store.tidy_films();
                tidied = Some(Instant::now());
            }
            thread::sleep(LOOK_EVERY);
            // An agent may have written a plan, and then there's something for its shortcut to show.
            let dogear = app.state::<Dogear>();
            if !step_box::is_ready(&dogear) {
                shortcut::settle(&app);
            }
            if windows::notebook_showing(&app) {
                let running = running::now(&dogear.settings());
                let now = Some(dogear.store.stamp());
                let is_other = std::mem::replace(&mut *lock(&dogear.running), running.clone()) != running;
                let is_news = std::mem::replace(&mut *lock(&dogear.seen), now) != now;
                if is_other || is_news {
                    let _ = app.emit(CHANGED, ());
                }
            }
        }
    });
}

#[tauri::command(async)]
pub fn notes(dogear: State<'_, Dogear>) -> Vec<Listed> {
    dogear.store.list()
}

/// Every note you marked fixed, with the deleted ones, for the statistics.
#[tauri::command(async)]
pub fn fixed_notes(dogear: State<'_, Dogear>) -> Result<Vec<Fixed>> {
    dogear.store.fixed()
}

/// The note was copied for Claude.
#[tauri::command(async)]
pub fn given_to_claude(app: AppHandle, dogear: State<'_, Dogear>, project: String, id: String) -> Result<()> {
    dogear.store.give(&project, &id)?;
    changed(&app)
}

#[tauri::command(async)]
pub fn close_note(app: AppHandle, dogear: State<'_, Dogear>, project: String, id: String) -> Result<()> {
    note_not_taken(&dogear.store, &project, &id)?;
    dogear.store.close(&project, &id)?;
    changed(&app)
}

/// Takes back Fixed or Still wrong.
#[tauri::command(async)]
pub fn check_again(app: AppHandle, dogear: State<'_, Dogear>, project: String, id: String) -> Result<()> {
    note_not_taken(&dogear.store, &project, &id)?;
    dogear.store.check_again(&project, &id)?;
    changed(&app)
}

#[tauri::command(async)]
pub fn send_back(app: AppHandle, dogear: State<'_, Dogear>, project: String, id: String, text: String) -> Result<()> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Error::said("Type what's still wrong first."));
    }
    note_not_taken(&dogear.store, &project, &id)?;
    dogear.store.send_back(&project, &id, text)?;
    changed(&app)
}

/// Changes what you said.
#[tauri::command(async)]
pub fn edit_note(app: AppHandle, dogear: State<'_, Dogear>, project: String, id: String, text: String) -> Result<()> {
    dogear.store.edit(&project, &id, &text)?;
    changed(&app)
}

#[tauri::command(async)]
pub fn add_to_note(app: AppHandle, dogear: State<'_, Dogear>, project: String, id: String, text: String) -> Result<()> {
    dogear.store.add(&project, &id, &text, Local::now())?;
    changed(&app)
}

/// You saw what somebody else noted, or you take that back.
#[tauri::command(async)]
pub fn same_here(app: AppHandle, dogear: State<'_, Dogear>, project: String, id: String, saw: bool) -> Result<()> {
    dogear.store.same_here(&project, &id, saw, Local::now())?;
    changed(&app)
}

/// Changes what you added, or removes it if there's no text.
#[tauri::command(async)]
pub fn edit_added(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    id: String,
    at: usize,
    text: String,
) -> Result<()> {
    dogear.store.edit_added(&project, &id, at, &text)?;
    changed(&app)
}

/// Says what the note is about. With neither, it's up to the AI again.
#[tauri::command(async)]
pub fn label_note(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    id: String,
    kind: String,
    part: String,
) -> Result<()> {
    dogear.store.label(&project, &id, &kind, &part)?;
    changed(&app)
}

/// Calls a part of the app something else in all of the project's notes.
#[tauri::command(async)]
pub fn rename_part(app: AppHandle, dogear: State<'_, Dogear>, project: String, from: String, to: String) -> Result<()> {
    dogear.store.rename_part(&project, &from, &to)?;
    changed(&app)
}

#[tauri::command(async)]
pub fn delete_note(app: AppHandle, dogear: State<'_, Dogear>, project: String, id: String) -> Result<()> {
    dogear.store.bin(&project, &id)?;
    changed(&app)
}

#[tauri::command(async)]
pub fn open_note_folder(app: AppHandle, dogear: State<'_, Dogear>, project: String, id: String) -> Result<()> {
    let folder = dogear.store.folder(&project, &id)?;
    app.opener()
        .open_path(folder.to_string_lossy(), None::<&str>)
        .map_err(|problem| Error::said(format!("The folder couldn't be opened: {problem}")))
}

fn changed(app: &AppHandle) -> Result<()> {
    let app = app.clone();
    thread::spawn(move || app.state::<Dogear>().changed(&app));
    Ok(())
}
