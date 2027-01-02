//! What the notebook does with a project's test cases (cases.rs). Testing them is a test plan like any other, so the rest is in
//! plan_page.rs and step_box.rs.

use chrono::Local;
use tauri::{AppHandle, State};

use crate::case_labels::CaseLabels;
use crate::cases::ListedCase;
use crate::error::Result;
use crate::plan_page::changed;
use crate::plans::ListedPlan;
use crate::running;
use crate::state::Dogear;

#[tauri::command(async)]
pub fn cases(dogear: State<'_, Dogear>) -> Vec<ListedCase> {
    dogear.store.cases()
}

/// Makes a test plan of these, for the version that's running, or gives the one that you're on already.
#[tauri::command(async)]
pub fn start_cases(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    names: Vec<String>,
) -> Result<ListedPlan> {
    let version = running::version(&dogear.settings(), &project);
    let plan = dogear.store.test_cases(&project, &names, &version, Local::now())?;
    changed(&app)?;
    Ok(plan)
}

/// Your own labels for it. What isn't in them stays as it is.
#[tauri::command(async)]
pub fn label_case(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    labels: CaseLabels,
) -> Result<()> {
    dogear.store.label_case(&project, &name, &labels)?;
    changed(&app)
}

/// It has to be tested again, and why. Without a reason it hasn't any more.
#[tauri::command(async)]
pub fn test_case_again(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    why: String,
) -> Result<()> {
    dogear.store.test_case_again(&project, &name, &why, Local::now())?;
    changed(&app)
}

/// Takes it out of the archive.
#[tauri::command(async)]
pub fn put_case_back(app: AppHandle, dogear: State<'_, Dogear>, project: String, name: String) -> Result<()> {
    dogear.store.archive_case(&project, &name, None)?;
    changed(&app)
}

#[tauri::command(async)]
pub fn delete_case(app: AppHandle, dogear: State<'_, Dogear>, project: String, name: String) -> Result<()> {
    dogear.store.bin_case(&project, &name)?;
    changed(&app)
}
