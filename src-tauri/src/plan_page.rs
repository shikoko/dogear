//! What the notebook, and the small box over the app, do with the test plans.

use std::path::PathBuf;
use std::thread;

use chrono::Local;
use serde::Deserialize;
use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::error::{Error, Result};
use crate::note::Note;
use crate::plan_answers::Verdict;
use crate::plan_lock;
use crate::plan_results::Results;
use crate::plans::ListedPlan;
use crate::same_plan;
use crate::shortcut;
use crate::state::Dogear;

/// What you say about a step.
#[derive(Deserialize)]
pub struct Said {
    verdict: Verdict,
    #[serde(default)]
    text: String,
}

#[tauri::command(async)]
pub fn plans(dogear: State<'_, Dogear>) -> Vec<ListedPlan> {
    dogear.store.plans_in_order()
}

#[tauri::command(async)]
pub fn add_plan(app: AppHandle, dogear: State<'_, Dogear>, project: String, text: String) -> Result<ListedPlan> {
    let plan = dogear.store.add_plan(&project, &text, Local::now())?;
    changed(&app)?;
    Ok(plan)
}

/// Answers a step, or takes the answer back if there's none. If it checks several notes, `keys` are the ones that this is
/// about. The step after it is the one you're on then, if `goOn`.
#[tauri::command(async)]
pub fn answer_step(
    window: WebviewWindow,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    keys: Vec<String>,
    answer: Option<Said>,
    go_on: bool,
) -> Result<()> {
    plan_lock::hold(window.app_handle(), &dogear, &project, &name)?;
    let answer = answer.as_ref().map(|said| (said.verdict, said.text.as_str()));
    dogear.store.answer_steps(&project, &name, &keys, answer, go_on)?;
    same_plan::went(&window, &dogear, &project, &name);
    moved(window.app_handle())
}

/// What's wrong at a step, typed in the notebook.
#[tauri::command(async)]
pub fn wrong_at_step(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    key: String,
    text: String,
) -> Result<()> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Error::said("Type what's wrong first."));
    }
    plan_lock::hold(&app, &dogear, &project, &name)?;
    let now = Local::now();
    let problem = "You wrote this in the notebook, so there's no image or video.";
    let page = dogear.store.plan(&project, &name)?.page_at(&key).to_string();
    let note = Note { text: text.into(), at: now.to_rfc3339(), page, problem: problem.into(), ..Note::default() };
    dogear.store.wrong_at(&project, &name, &key, &note, now)?;
    changed(&app)
}

#[tauri::command(async)]
pub fn go_to_step(
    window: WebviewWindow,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    key: String,
) -> Result<()> {
    dogear.store.go_to_step(&project, &name, &key)?;
    same_plan::went(&window, &dogear, &project, &name);
    moved(window.app_handle())
}

/// Who tests the plan: `anyone`, `everyone` or a person's number.
#[tauri::command(async)]
pub fn set_testers(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    testers: String,
) -> Result<()> {
    plan_lock::not_taken(&dogear.store.plan(&project, &name)?)?;
    dogear.store.set_testers(&project, &name, &testers)?;
    changed(&app)
}

/// Whose answer counts at a step that not everyone agrees on.
#[tauri::command(async)]
pub fn choose_answer(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    key: String,
    person: u32,
) -> Result<()> {
    dogear.store.choose_answer(&project, &name, &key, person)?;
    changed(&app)
}

/// Ends the plan, or goes on with it.
#[tauri::command(async)]
pub fn end_plan(app: AppHandle, dogear: State<'_, Dogear>, project: String, name: String, end: bool) -> Result<()> {
    plan_lock::hold(&app, &dogear, &project, &name)?;
    dogear.store.end_plan(&project, &name, end)?;
    changed(&app)
}

/// Takes the plan out of the archive.
#[tauri::command(async)]
pub fn put_plan_back(app: AppHandle, dogear: State<'_, Dogear>, project: String, name: String) -> Result<()> {
    dogear.store.put_back(&project, &name)?;
    changed(&app)
}

/// How it went so far, in words for your coding agent.
#[tauri::command(async)]
pub fn plan_results(dogear: State<'_, Dogear>, project: String, name: String) -> Result<Results> {
    dogear.store.results(&project, Some(&name))
}

/// The results were copied, with these notes.
#[tauri::command(async)]
pub fn told_results(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    notes: Vec<String>,
) -> Result<()> {
    dogear.store.told_results(&project, &name, &notes)?;
    changed(&app)
}

#[tauri::command(async)]
pub fn delete_plan(app: AppHandle, dogear: State<'_, Dogear>, project: String, name: String) -> Result<()> {
    if dogear.command.is_of(&project, &name) {
        return Err(Error::said("One of its commands is still running. Stop it first."));
    }
    if dogear.alone.is_of(&project, &name) {
        return Err(Error::said("Dogear is going through its steps. Stop that first."));
    }
    plan_lock::not_taken(&dogear.store.plan(&project, &name)?)?;
    dogear.store.bin_plan(&project, &name)?;
    changed(&app)
}

/// Where a project's plans go, and the file there that says how to write one.
#[tauri::command(async)]
pub fn plan_guide(dogear: State<'_, Dogear>, project: String) -> Result<PathBuf> {
    dogear.store.plan_guide(&project)
}

/// Something about the plans or the notes changed, for both windows.
pub fn changed(app: &AppHandle) -> Result<()> {
    same_plan::read_again(app, &app.state::<Dogear>());
    moved(app)
}

/// The same, once the small box knows of it.
pub fn moved(app: &AppHandle) -> Result<()> {
    let app = app.clone();
    thread::spawn(move || {
        app.state::<Dogear>().changed(&app);
        // There may be a plan to test now, or none.
        shortcut::settle(&app);
    });
    Ok(())
}
