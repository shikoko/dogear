//! The wiki in the small box over the app: a page with its buttons, or the list that finds one. It's the note box's window, as
//! a test plan's step is (step_box.rs), and a note you begin there belongs to the page.

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::error::Result;
use crate::note_box::{OPENED, Wanted};
use crate::pending::{OnStep, Pending, View};
use crate::settings::Settings;
use crate::state::Dogear;
use crate::store::Store;
use crate::turns::lock;
use crate::{plan_lock, running, step_box, windows};

/// Where you are in a wiki.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct OnWiki {
    pub project: String,
    /// The page that's open, by its name. Empty if it's the list.
    pub page: String,
    /// Where you are in the app, as it calls that. Its pages come first in the list.
    pub area: String,
}

/// The wiki to show over an app of this project, or another one if it has none. It opens at the page you read last, unless
/// you've gone somewhere else in the app since: then it's the list, with the pages of where you are.
pub fn over(dogear: &Dogear, project: Option<&str>) -> Option<OnWiki> {
    let wikis = dogear.store.wikis();
    let its = wikis.iter().find(|it| Some(it.as_str()) == project).or(wikis.first())?;
    let area = running::area(&dogear.settings(), its);
    let last = lock(&dogear.read).get(its).cloned().unwrap_or_default();
    let page = if is_there_still(&dogear.store, &last, &area) { last.page } else { String::new() };
    Some(OnWiki { project: its.clone(), page, area })
}

fn is_there_still(store: &Store, last: &OnWiki, area: &str) -> bool {
    let Ok(page) = store.page(&last.project, &last.page) else { return false };
    let is_here = page.page.place.split(',').any(|place| place.trim().to_lowercase() == area.to_lowercase());
    !page.archived && (area.is_empty() || last.area == area || is_here)
}

/// The page that a step is about, if it's there.
fn at_step(dogear: &Dogear, step: &OnStep) -> Option<OnWiki> {
    let (project, page) = step.its_page()?;
    dogear.store.page(&project, &page).ok().filter(|page| !page.archived)?;
    let area = running::area(&dogear.settings(), &project);
    Some(OnWiki { project, page, area })
}

/// You turned to a page, or to the list.
fn turned_to(dogear: &Dogear, project: &str, page: &str) {
    let area = running::area(&dogear.settings(), project);
    let on = OnWiki { project: project.into(), page: page.into(), area };
    lock(&dogear.read).insert(project.into(), on);
}

/// From the step of a plan to the wiki in the same box, or back.
pub fn turn_to(app: &AppHandle, dogear: &Dogear, pending: &mut Pending, wanted: Wanted) {
    if pending.showing() == Some(wanted) {
        return;
    }
    let project = pending.wiki.as_ref().map(|wiki| wiki.project.clone());
    let project = project.or(pending.step.as_ref().map(|step| step.project.clone())).or(pending.project.clone());
    if wanted == Wanted::Wiki {
        let its = pending.step.as_ref().and_then(|step| at_step(dogear, step));
        pending.wiki = its.or_else(|| over(dogear, project.as_deref()));
    } else if let Some(step) = step_box::step_for(&dogear.store, project.as_deref(), Wanted::Plan) {
        (pending.step, pending.wiki) = (Some(step), None);
        plan_lock::start_in_box(app);
    }
}

/// The page that a note belongs to from the start: the one of the step you're on, or else the one that's open in the notebook.
pub fn page_for(
    app: &AppHandle,
    dogear: &Dogear,
    project: Option<&str>,
    step: Option<&OnStep>,
) -> Option<(String, String)> {
    if let Some(step) = step.filter(|step| step.is_about_it()) {
        return step.its_page();
    }
    let open = lock(&dogear.page_in_notebook).clone()?;
    (Some(open.0.as_str()) == project && windows::notebook_showing(app)).then_some(open)
}

/// What the box says about the wiki: its shortcut, which project's pages there are, and what the note's page is called. The
/// pages themselves, and their notes, take longer to read, so the window asks for them apart.
pub fn tell(store: &Store, view: &mut View, settings: &Settings) {
    if !view.pages_of.is_empty() && !store.has_wiki(&view.pages_of) {
        view.pages_of.clear();
    }
    if view.wiki.is_some() || !view.pages_of.is_empty() {
        view.wiki_shortcut = settings.wiki_shortcut.clone();
    }
    if !view.page.is_empty() {
        view.page_title = store.page(&view.pages_of, &view.page).map(|it| it.page.title).unwrap_or_default();
    }
    if view.wiki.is_some() {
        view.running = running::now(settings);
    }
}

/// The box shows another page. Empty for the list.
#[tauri::command(async)]
pub fn turn_page(dogear: State<'_, Dogear>, project: String, name: String) {
    if let Some(wiki) = lock(&dogear.pending).as_mut().and_then(|pending| pending.wiki.as_mut()) {
        wiki.page.clone_from(&name);
    }
    turned_to(&dogear, &project, &name);
}

/// The notebook shows this page now. Empty if it shows something else.
#[tauri::command(async)]
pub fn page_in_notebook(dogear: State<'_, Dogear>, project: String, name: String) {
    let is_page = !name.is_empty();
    *lock(&dogear.page_in_notebook) = is_page.then(|| (project.clone(), name.clone()));
    if is_page {
        turned_to(&dogear, &project, &name);
    }
}

/// Begins to choose the page that the note belongs to, or stops that.
#[tauri::command(async)]
pub fn choose_page(app: AppHandle, dogear: State<'_, Dogear>, choosing: bool) -> Result<()> {
    if let Some(pending) = lock(&dogear.pending).as_mut() {
        pending.choosing = choosing && !pending.reading;
    }
    app.emit_to(windows::NOTE, OPENED, ())?;
    Ok(())
}

/// The note belongs to this page, or to none if it has no name.
#[tauri::command(async)]
pub fn note_is_about(app: AppHandle, dogear: State<'_, Dogear>, name: String) -> Result<()> {
    if let Some(pending) = lock(&dogear.pending).as_mut() {
        let project = pending.goes_to().unwrap_or_default().to_string();
        pending.page = (!name.is_empty()).then_some((project, name));
        pending.choosing = false;
    }
    app.emit_to(windows::NOTE, OPENED, ())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use chrono::Local;

    use super::*;

    #[test]
    fn it_opens_at_the_last_page_until_you_are_somewhere_else() {
        let folder = tempfile::tempdir().unwrap();
        let dogear = Dogear::open(folder.path().to_path_buf());
        assert_eq!(over(&dogear, Some("Town")), None);
        let page = |project: &str, name: &str| {
            let text = format!("# {name}\nPage: {name}\nKind: Places\nWhere: Harbour, Town square\n");
            dogear.store.put_page(project, &text, &[], Local::now()).unwrap();
        };
        page("Town", "well");
        page("Paint", "red");
        let open = |project| over(&dogear, project).map(|it| (it.project, it.page)).unwrap();
        let on = |project: &str, page: &str| (project.to_string(), page.to_string());
        assert_eq!((open(Some("Town")), open(Some("Lantern"))), (on("Town", ""), on("Paint", "")));
        turned_to(&dogear, "Town", "well");
        assert_eq!((open(Some("Town")), open(Some("Paint"))), (on("Town", "well"), on("Paint", "")));
        let last = OnWiki { project: "Town".into(), page: "well".into(), area: "Mill".into() };
        for (area, stays) in [("", true), ("Mill", true), ("town square", true), ("Old Street", false)] {
            assert_eq!(is_there_still(&dogear.store, &last, area), stays, "{area}");
        }
        dogear.store.archive_page("Town", "well", Some(Local::now())).unwrap();
        assert_eq!(open(Some("Town")), on("Town", ""));
    }
}
