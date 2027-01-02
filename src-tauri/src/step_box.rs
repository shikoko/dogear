//! The small box that shows the step of a test plan you're on, over the app you're testing. It's the note box's window, so
//! saying what's wrong needs no other one, and the picture for it is taken as soon as the box is there.

use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager, State};

use crate::error::Result;
use crate::note;
use crate::note_box::{self, OPENED, Wanted};
use crate::pending::{OnStep, Pending, View};
use crate::plan_order::first_for;
use crate::plans::ListedPlan;
use crate::settings::Settings;
use crate::state::Dogear;
use crate::store::Store;
use crate::turns::lock;
use crate::{plan_lock, plan_page, running, same_plan, target, wiki_box, windows};

/// The step to show for each project that has a plan to test. It's known before you press the shortcut, as reading all the
/// plans takes a moment.
#[derive(Default)]
pub struct Ready {
    /// How the plans were then.
    stamp: Option<u64>,
    steps: Vec<OnStep>,
    /// There was a wiki, which has a shortcut of its own.
    wiki: bool,
}

/// Reads the plans for the shortcut, and looks whether there's a wiki. Says whether there's a plan to test, and whether
/// there's a page to read.
pub fn get_ready(dogear: &Dogear) -> (bool, bool) {
    let stamp = Some(dogear.store.plans_stamp());
    let steps: Vec<_> = dogear.store.live_plans().into_iter().map(OnStep::of).collect();
    let (is_any, wiki) = (!steps.is_empty(), !dogear.store.wikis().is_empty());
    *lock(&dogear.ready) = Ready { stamp, steps, wiki };
    (is_any, wiki)
}

/// No plan changed since they were read, and the first page didn't come, or the last one go.
pub fn is_ready(dogear: &Dogear) -> bool {
    let (stamp, wiki) = (dogear.store.plans_stamp(), !dogear.store.wikis().is_empty());
    let ready = lock(&dogear.ready);
    ready.stamp == Some(stamp) && ready.wiki == wiki
}

/// The step of the plan that was the one to show when they were read. None if nothing is left to do in it since.
pub fn ready_step(store: &Store, ready: &Mutex<Ready>, project: Option<&str>) -> Option<OnStep> {
    let steps = lock(ready).steps.clone();
    let it = first_for(project, steps, |step| &step.project)?;
    store.plan(&it.project, &it.plan).ok().filter(ListedPlan::is_live).map(OnStep::of)
}

/// The box shows a step that was ready. If another plan comes first since, it shows that one now.
pub fn check(app: &AppHandle, number: i64) {
    let dogear = app.state::<Dogear>();
    let showing = || {
        let pending = lock(&dogear.pending);
        let pending = pending.as_ref().filter(|pending| pending.reading && pending.number == number)?;
        Some((pending.project.clone(), pending.step.clone()?))
    };
    let Some((project, before)) = showing() else { return };
    let Some(step) = step_for(&dogear.store, project.as_deref(), Wanted::Plan) else { return };
    let is_same = |other: &OnStep| (&other.project, &other.plan) == (&before.project, &before.plan);
    // You can have gone on to another one yourself.
    if is_same(&step) || !showing().is_some_and(|(_, now)| is_same(&now)) {
        return;
    }
    if let Some(pending) = lock(&dogear.pending).as_mut().filter(|pending| pending.number == number) {
        pending.step = Some(step);
    }
    let _ = app.emit_to(windows::NOTE, OPENED, ());
}

/// The step to show, or the one an ordinary note is probably about. `project` is the one of the app in front.
pub fn step_for(store: &Store, project: Option<&str>, wanted: Wanted) -> Option<OnStep> {
    if wanted == Wanted::Plan {
        return store.live_plan(project).map(OnStep::of);
    }
    store.testing(project?).map(|(mut plan, step)| {
        plan.on = step.key;
        OnStep::of(plan)
    })
}

/// From the step to a note. You may have gone to another step since the box opened.
pub fn write(store: &Store, pending: &mut Pending, wrong: bool) {
    let Some(step) = &pending.step else { return };
    if let Ok(plan) = store.plan(&step.project, &step.plan) {
        pending.step = Some(OnStep::of(plan));
    }
    pending.write(wrong);
}

/// What the box shows. The plan is read again every time: your agent may have changed it.
pub fn view(store: &Store, pending: &Pending, settings: &Settings) -> View {
    let mut view = pending.view(settings);
    if pending.goes_to().is_none() {
        let all = settings.projects(store.root());
        view.projects = all.iter().map(|project| settings.name_of(project).to_string()).collect();
    }
    wiki_box::tell(store, &mut view, settings);
    if let Some(step) = pending.step.as_ref().filter(|_| pending.showing() == Some(Wanted::Plan)) {
        view.plan = store.plan(&step.project, &step.plan).ok();
        if pending.project.as_deref() == Some(&step.project) {
            view.version = note::version_of(&pending.told.place);
        }
        if view.plan.as_ref().is_some_and(ListedPlan::is_live) {
            view.plan_shortcut = settings.plan_shortcut.clone();
        }
        let checks = view.plan.as_ref().and_then(|plan| plan.step(&plan.on)).map(|step| step.note.clone());
        view.checks = checks.filter(|id| !id.is_empty()).and_then(|id| store.one(&step.project, &id).ok());
        let several = view.plan.as_ref().map(|plan| plan.notes_at(&plan.on)).unwrap_or_default();
        view.notes = several.iter().filter_map(|id| store.one(&step.project, id).ok()).collect();
        let made = view.plan.as_ref().and_then(|plan| plan.noted.get(&plan.on)).into_iter().flatten();
        let made = made.filter(|id| view.checks.as_ref().is_none_or(|checks| checks.id != **id));
        let made = made.filter_map(|id| store.one(&step.project, id).ok()).filter(|it| it.note.is_to_do());
        view.made = made.collect();
        view.running = running::now(settings);
        view.offline = pending.offline;
        view.free = view.plan.as_ref().is_some_and(|plan| plan.is_taken() && has_free(store, &plan.project));
    }
    view
}

fn has_free(store: &Store, project: &str) -> bool {
    store.free_plan(Some(project)).is_some()
}

/// Something's wrong at the step: the box is for your words now, with the picture that's there already.
#[tauri::command(async)]
pub fn write_on_step(app: AppHandle, dogear: State<'_, Dogear>) -> Result<()> {
    if let Some(pending) = lock(&dogear.pending).as_mut() {
        note_box::write_on(&app, &dogear, pending, true);
    }
    app.emit_to(windows::NOTE, OPENED, ())?;
    Ok(())
}

/// Something's wrong at the step, and the notes you made there say what.
#[tauri::command(async)]
pub fn wrong_as_noted(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    key: String,
) -> Result<()> {
    plan_lock::hold(&app, &dogear, &project, &name)?;
    dogear.store.wrong_as_noted(&project, &name, &key)?;
    plan_page::changed(&app)
}

/// Back to the step, without a note.
#[tauri::command(async)]
pub fn back_to_step(app: AppHandle, dogear: State<'_, Dogear>) -> Result<()> {
    same_plan::back_in_box(&dogear);
    let mut writing = lock(&dogear.pending);
    let Some(pending) = writing.as_mut() else { return Ok(()) };
    let was_large = pending.drawing;
    (pending.reading, pending.drawing) = (true, false);
    let (hwnd, needs) = (pending.target.hwnd, pending.needs());
    drop(writing);
    app.emit_to(windows::NOTE, OPENED, ())?;
    if was_large { windows::show_note(&app, target::place(hwnd), needs) } else { Ok(()) }
}

/// What to go on with after this plan. The box is at its end already when it asks, as every plan has to be read for it.
#[tauri::command(async)]
pub fn plan_after(dogear: State<'_, Dogear>, project: String, name: String) -> Option<ListedPlan> {
    dogear.store.plan_after(&project, &name)
}

/// Goes on with this plan, in the same box. It's the one you're testing from then on, so the shortcut shows it too.
#[tauri::command(async)]
pub fn go_on_in_box(app: AppHandle, dogear: State<'_, Dogear>, project: String, name: String) -> Result<()> {
    let plan = dogear.store.plan(&project, &name)?;
    dogear.store.go_to_step(&project, &name, &plan.on)?;
    if let Some(pending) = lock(&dogear.pending).as_mut().filter(|pending| pending.reading) {
        (pending.step, pending.offline) = (Some(OnStep::of(plan)), false);
    }
    // The notebook goes along once it reads the plans again.
    lock(&dogear.same_plan).box_went(&project, &name);
    app.emit_to(windows::NOTE, OPENED, ())?;
    plan_lock::start_in_box(&app);
    plan_page::moved(&app)
}

/// You copied a command, so the app has the keyboard now, to paste it there. The step goes on showing.
#[tauri::command(async)]
pub fn back_to_app(app: AppHandle, dogear: State<'_, Dogear>) {
    let hwnd = lock(&dogear.pending).as_ref().filter(|pending| pending.reading).map(|pending| pending.target.hwnd);
    if let Some(hwnd) = hwnd {
        target::bring_up(hwnd);
        note_box::went_on(&app);
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::note::{Note, Status};
    use crate::plan_answers::Verdict;
    use crate::save::Kept;
    use crate::target::Target;
    use crate::told::Told;
    use chrono::Local;

    /// The step that's showing over an app of this project, which says that it's version 0.4.11.
    pub fn over(store: &Store, project: Option<&str>) -> Pending {
        let place = [("version".to_string(), "0.4.11".into())].into_iter().collect();
        Pending {
            number: 1,
            target: Target::none(),
            pressed: Local::now(),
            project: project.map(str::to_string),
            video: false,
            kept: Kept::default(),
            whole: None,
            told: Told { place, ..Told::default() },
            no_clip: String::new(),
            problem: String::new(),
            drawing: false,
            step: step_for(store, project, Wanted::Plan),
            reading: true,
            wiki: None,
            page: None,
            choosing: false,
            went_on: false,
            still_to_come: false,
            offline: false,
        }
    }

    #[test]
    fn only_the_plans_own_app_has_a_version_to_compare() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        store.add_plan("Town", "- One\n- Two", Local::now()).unwrap();
        for (project, version) in [(Some("Town"), "0.4.11"), (Some("Paint"), ""), (None, "")] {
            assert_eq!(view(&store, &over(&store, project), &Settings::default()).version, version, "{project:?}");
        }
    }

    #[test]
    fn the_shortcut_is_named_for_as_long_as_it_shows_this_plan() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        let plan = store.add_plan("Town", "- One\n- Two", Local::now()).unwrap();
        let pending = over(&store, Some("Town"));
        let shown = |settings: &Settings| view(&store, &pending, settings).plan_shortcut;
        assert_eq!(shown(&Settings::default()), "Alt+A");
        assert_eq!(shown(&Settings { plan_shortcut: String::new(), ..Settings::default() }), "");
        store.end_plan("Town", &plan.name, true).unwrap();
        assert_eq!(shown(&Settings::default()), "");
    }

    #[test]
    fn a_step_shows_the_notes_you_made_there() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        let plan = store.add_plan("Town", "- One\n- Two", Local::now()).unwrap();
        let pending = over(&store, Some("Town"));
        assert!(pending.step.as_ref().unwrap().aside, "you haven't begun");
        let note = pending.note("Dry");
        let made = store.note_at("Town", &plan.name, "one", &note, Local::now()).unwrap();
        store.create("Town", &Note { text: "Another".into(), ..note }, Local::now()).unwrap();
        let shown = || view(&store, &pending, &Settings::default()).made;
        assert_eq!(shown().iter().map(|it| it.id.as_str()).collect::<Vec<_>>(), [&made.id]);
        store.change("Town", &made.id, |note| note.status = Status::Check).unwrap();
        assert!(shown().is_empty(), "there's a fix");
        store.go_to_step("Town", &plan.name, "one").unwrap();
        assert!(!step_for(&store, Some("Town"), Wanted::Either).unwrap().aside);
    }

    #[test]
    fn a_step_is_shown_for_any_app_and_a_note_is_only_about_its_own() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        assert_eq!(step_for(&store, Some("Town"), Wanted::Plan), None);
        let plan = store.add_plan("Town", "- One\n- Two", Local::now()).unwrap();
        store.answer_step("Town", &plan.name, "one", Some((Verdict::Done, "")), true).unwrap();
        for project in [Some("Town"), Some("Paint"), None] {
            let step = step_for(&store, project, Wanted::Plan).unwrap();
            assert_eq!((step.project.as_str(), step.key.as_str(), step.place.as_str()), ("Town", "two", "Step 2 of 2"));
        }
        assert_eq!(step_for(&store, Some("Town"), Wanted::Either).unwrap().key, "two");
        assert_eq!(step_for(&store, Some("Paint"), Wanted::Either), None);
        assert_eq!(step_for(&store, None, Wanted::Video), None);
    }

    #[test]
    fn a_step_thats_ready_is_read_again_and_goes_once_its_plan_is_over() {
        let folder = tempfile::tempdir().unwrap();
        let dogear = Dogear::open(folder.path().to_path_buf());
        let store = &dogear.store;
        let ready = |project| ready_step(store, &dogear.ready, project).map(|step| (step.project, step.key));
        assert!(!get_ready(&dogear).0 && is_ready(&dogear));
        assert_eq!(ready(Some("Town")), None);
        let town = store.add_plan("Town", "- One\n- Two", Local::now()).unwrap();
        store.add_plan("Paint", "- Red", Local::now()).unwrap();
        assert!(!is_ready(&dogear));
        assert!(get_ready(&dogear).0 && is_ready(&dogear));
        assert_eq!(ready(Some("Town")), Some(("Town".into(), "one".into())));
        assert_eq!(ready(Some("Paint")), Some(("Paint".into(), "red".into())));
        for project in [Some("Lantern"), None] {
            assert_eq!(ready(project), step_for(store, project, Wanted::Plan).map(|step| (step.project, step.key)));
        }
        store.answer_step("Town", &town.name, "one", Some((Verdict::Done, "")), true).unwrap();
        assert_eq!(ready(Some("Town")), Some(("Town".into(), "two".into())));
        store.end_plan("Town", &town.name, true).unwrap();
        assert_eq!(ready(Some("Town")), None);
    }
}
