//! What the notebook, and the small box over the app, do with the pages of a project's wiki (wiki.rs). Their buttons ask the
//! app by way of there.rs and in_app.rs, as a test plan's do.

use chrono::Local;
use tauri::{AppHandle, State};

use crate::error::{Error, Result};
use crate::note::Note;
use crate::plan_page::changed;
use crate::plans::ListedPlan;
use crate::running;
use crate::state::Dogear;
use crate::wiki::ListedPage;

#[tauri::command(async)]
pub fn pages(dogear: State<'_, Dogear>) -> Vec<ListedPage> {
    dogear.store.pages()
}

/// You opened it, so it isn't new or changed any more.
#[tauri::command(async)]
pub fn open_page(app: AppHandle, dogear: State<'_, Dogear>, project: String, name: String) -> Result<()> {
    if dogear.store.open_page(&project, &name)? { changed(&app) } else { Ok(()) }
}

/// Takes the page out of the archive.
#[tauri::command(async)]
pub fn put_page_back(app: AppHandle, dogear: State<'_, Dogear>, project: String, name: String) -> Result<()> {
    dogear.store.archive_page(&project, &name, None)?;
    changed(&app)
}

#[tauri::command(async)]
pub fn delete_page(app: AppHandle, dogear: State<'_, Dogear>, project: String, name: String) -> Result<()> {
    dogear.store.bin_page(&project, &name)?;
    changed(&app)
}

/// A note about the page, typed in the notebook.
#[tauri::command(async)]
pub fn note_on_page(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    text: String,
) -> Result<()> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Error::said("Type what's wrong first."));
    }
    let now = Local::now();
    let problem = "You wrote this in the notebook, so there's no image or video.";
    let note = Note { text: text.into(), at: now.to_rfc3339(), page: name, problem: problem.into(), ..Note::default() };
    dogear.store.create(&project, &note, now)?;
    changed(&app)
}

/// Puts a note on another page, or on none if it has no name.
#[tauri::command(async)]
pub fn put_on_page(app: AppHandle, dogear: State<'_, Dogear>, project: String, id: String, name: String) -> Result<()> {
    dogear.store.put_on_page(&project, &id, &name)?;
    changed(&app)
}

/// Makes a test plan of the page's steps, for the version that's running, or gives the one that you're on already.
#[tauri::command(async)]
pub fn test_page(app: AppHandle, dogear: State<'_, Dogear>, project: String, name: String) -> Result<ListedPlan> {
    let running = running::now(&dogear.settings()).into_iter().filter(|app| app.project == project);
    let version = running.map(|app| app.version).find(|version| !version.is_empty()).unwrap_or_default();
    let plan = dogear.store.test_page(&project, &name, &version, Local::now())?;
    changed(&app)?;
    Ok(plan)
}
