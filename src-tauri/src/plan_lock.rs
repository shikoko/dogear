//! Starting a test plan of a shared project: the others see that you're on it, and can't answer it meanwhile. Only the
//! server can say who was first, so without a connection you can only go on with what you've started. In a project of your
//! own there's nothing to ask.

use std::thread;
use std::time::Instant;

use dogear_copy::Problem;
use dogear_copy::server::Server;
use dogear_copy::shared::{OfProject, Together};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::cloud::Known;
use crate::error::{Error, Result};
use crate::note_box::OPENED;
use crate::pending::OnStep;
use crate::people_page::{find, said, waiting};
use crate::plans::ListedPlan;
use crate::state::{CHANGED, Dogear};
use crate::store::Store;
use crate::together::TOGETHER;
use crate::turns::lock;
use crate::who::{Held, Lock, Who};
use crate::windows;

const OFFLINE: &str = "There's no connection, so Dogear can't tell whether someone is on this plan. You can go on with one that you've started.";

/// Who has the plan after you asked for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Got {
    Yours,
    Theirs,
    /// Nobody can say.
    Offline,
}

/// Starts a plan, if you aren't on it already. `from` is the person you take it over from.
fn start(app: &AppHandle, dogear: &Dogear, project: &str, plan: &str, mut from: Option<u32>) -> Result<Got> {
    let held = {
        let known = dogear.cloud.known();
        let Some(it) = known.kept.together(project) else { return Ok(Got::Yours) };
        let held = it.now.locks.iter().find(|lock| lock.plan == plan).map(|lock| lock.person);
        if held == Some(it.me) {
            return Ok(Got::Yours);
        }
        held
    };
    if dogear.store.plan(project, plan)?.each.is_some() {
        // One for everyone doesn't lock. Somebody can still have it from before it was that, and gives it back (give_back).
        if held.is_none() {
            return Ok(Got::Yours);
        }
        from = held;
    }
    waiting(|| {
        let (it, server) = find(dogear, project)?;
        match server.start(&it.there, plan, from) {
            Ok(lock) => {
                let got = if lock.person == it.me { Got::Yours } else { Got::Theirs };
                change(app, dogear, project, plan, Some(lock));
                Ok(got)
            }
            Err(Problem::Offline) => Ok(Got::Offline),
            Err(problem) => Err(said(problem)),
        }
    })
}

/// Before you answer anything in a plan. The first answer starts it, too.
pub fn hold(app: &AppHandle, dogear: &Dogear, project: &str, plan: &str) -> Result<()> {
    if dogear.cloud.known().kept.together(project).is_none() {
        return Ok(());
    }
    // One that somebody else has finished can still be changed.
    let done = dogear.store.plan(project, plan)?;
    let from = done.held.as_ref().filter(|held| !held.mine && !done.is_taken()).map(|held| held.number);
    match start(app, dogear, project, plan, from)? {
        Got::Yours => Ok(()),
        Got::Theirs => not_taken(&dogear.store.plan(project, plan)?),
        Got::Offline => Err(Error::said(OFFLINE)),
    }
}

/// Only who's on it can change it.
pub fn not_taken(plan: &ListedPlan) -> Result<()> {
    match &plan.held {
        Some(Held { name, .. }) if plan.is_taken() => Err(Error::said(format!("{name} is on this plan."))),
        _ => Ok(()),
    }
}

/// What you say about a note is the answer to the step that checks it, too.
pub fn note_not_taken(store: &Store, project: &str, note: &str) -> Result<()> {
    if !store.who(project).is_shared() {
        return Ok(());
    }
    let plans = store.plans();
    let checks = |plan: &&ListedPlan| plan.project == project && plan.plan.steps().any(|step| step.note == note);
    match plans.iter().filter(checks).find(|plan| plan.is_taken()) {
        Some(ListedPlan { held: Some(Held { name, .. }), plan, .. }) => {
            Err(Error::said(format!("{name} is testing this, in \"{}\".", plan.title)))
        }
        _ => Ok(()),
    }
}

/// Somebody else has the plan now, or nobody. The others hear of it from the server.
fn change(app: &AppHandle, dogear: &Dogear, project: &str, plan: &str, now: Option<Lock>) {
    {
        let mut guard = dogear.cloud.known();
        let known = &mut *guard;
        let Some(it) = known.kept.shared.iter_mut().find(|it| it.here == project) else { return };
        let key = (project.to_string(), plan.to_string());
        if now.is_some() {
            known.back.remove(&key)
        } else {
            known.back.insert(key)
        };
        known.locked.insert(project.into(), Instant::now());
        it.now.locks.retain(|lock| lock.plan != plan);
        it.now.locks.extend(now);
        let _ = keep(&dogear.store, it);
        // It's the same again after the next round.
        let _ = known.kept.save(dogear.store.root());
    }
    tell(app, dogear);
}

/// Writes down who is on which plan, for everything that reads the plans. True if that's news.
fn keep(store: &Store, it: &Together) -> bool {
    let names = it.people.iter().map(|person| (person.number, person.name.clone())).collect();
    let git = it.now.members.iter().filter(|member| member.git).map(|member| member.person).collect();
    let members = it.now.members.iter().map(|member| member.person).collect();
    let who = Who { me: it.me, names, members, git, locks: it.now.locks.clone(), lost: Vec::new() };
    store.keep_who(&it.here, who).unwrap_or(false)
}

/// The windows read the plans again.
pub fn tell(app: &AppHandle, dogear: &Dogear) {
    let _ = app.emit(CHANGED, ());
    let _ = app.emit(TOGETHER, ());
    if lock(&dogear.pending).as_ref().is_some_and(|pending| pending.reading) {
        let _ = app.emit_to(windows::NOTE, OPENED, ());
    }
}

/// What a round said about a project's plans is old if you've started one, or handed one back, since the round began.
pub fn learn(store: &Store, known: &mut Known, here: &str, begun: Instant, before: Vec<Lock>) -> bool {
    let is_old = known.locked.get(here).is_some_and(|at| *at > begun);
    let Some(it) = known.kept.shared.iter_mut().find(|it| it.here == here) else { return false };
    if is_old {
        it.now.locks = before;
    }
    keep(store, it)
}

/// Hands back the plans that you've finished here, and the ones that you asked to. It's after your answers are there.
pub fn give_back(dogear: &Dogear, server: &Server, it: &Together, me: u32, of: &mut OfProject) {
    let asked = |plan: &str| (it.here.clone(), plan.to_string());
    of.locks.retain(|lock| {
        let is_asked = dogear.cloud.known().back.contains(&asked(&lock.plan));
        let is_open = |plan: &ListedPlan| !plan.is_live() || plan.each.is_some();
        let is_over = || dogear.store.plan(&it.here, &lock.plan).map_or(true, |plan| is_open(&plan));
        if lock.person != me || !(is_asked || is_over()) {
            return true;
        }
        if server.hand_back(&it.there, &lock.plan).is_ok() {
            dogear.cloud.known().back.remove(&asked(&lock.plan));
        }
        false
    });
}

/// You start a plan in the notebook, or take it over from the one who's on it. False if somebody else was quicker.
#[tauri::command(async)]
pub fn start_plan(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    from: Option<u32>,
) -> Result<bool> {
    match start(&app, &dogear, &project, &name, from)? {
        Got::Offline => Err(Error::said(OFFLINE)),
        got => Ok(got == Got::Yours),
    }
}

/// You aren't on it any more, and what you answered stays.
#[tauri::command(async)]
pub fn hand_back(app: AppHandle, dogear: State<'_, Dogear>, project: String, name: String) {
    change(&app, &dogear, &project, &name, None);
    dogear.cloud.ask(&app, |_| ());
}

/// The small box shows a plan's step, so you start the plan. The step doesn't wait for that.
pub fn start_in_box(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        let dogear = app.state::<Dogear>();
        let step = lock(&dogear.pending).as_ref().filter(|pending| pending.reading).and_then(|it| it.step.clone());
        let Some(step) = step.filter(|step| !step.key.is_empty()) else { return };
        let plan = dogear.store.plan(&step.project, &step.plan);
        if !plan.is_ok_and(|plan| plan.is_live() && !plan.is_waiting() && !plan.is_taken()) {
            return;
        }
        let offline = matches!(start(&app, &dogear, &step.project, &step.plan, None), Ok(Got::Offline));
        let is_news = lock(&dogear.pending)
            .as_mut()
            .is_some_and(|pending| std::mem::replace(&mut pending.offline, offline) != offline);
        if is_news {
            tell(&app, &dogear);
        }
    });
}

/// From a plan that somebody else is on to the next free one.
#[tauri::command(async)]
pub fn next_in_box(app: AppHandle, dogear: State<'_, Dogear>) -> Result<()> {
    if let Some(pending) = lock(&dogear.pending).as_mut().filter(|pending| pending.reading) {
        let project = pending.step.as_ref().map(|step| step.project.clone());
        if let Some(project) = &project {
            dogear.store.lost_seen(project)?;
        }
        if let Some(plan) = dogear.store.free_plan(project.as_deref()) {
            pending.step = Some(OnStep::of(plan));
        }
        pending.offline = false;
    }
    start_in_box(&app);
    tell(&app, &dogear);
    Ok(())
}

/// There may be a connection now.
#[tauri::command(async)]
pub fn try_again_in_box(app: AppHandle) {
    start_in_box(&app);
}

#[cfg(test)]
mod tests {
    use chrono::Local;
    use dogear_copy::Kept;
    use dogear_copy::shared::Person;

    use super::*;

    const ME: u32 = 1;

    fn on(plan: &str, person: u32) -> Lock {
        Lock { plan: plan.into(), person, since: 1, last: 1 }
    }

    /// A project that Ana shares with you, with two plans, and who is on them.
    fn town(locks: Vec<Lock>) -> (tempfile::TempDir, Store, Known) {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        for plan in ["sea", "rain"] {
            store
                .add_plan("Town", &format!("# The {plan}\nBranch: {plan}\n- Look [note: 1 the-lamp]"), Local::now())
                .unwrap();
        }
        let mut kept = Kept::default();
        kept.share("Town");
        let it = &mut kept.shared[0];
        it.people = ["Bogdan", "Ana"]
            .iter()
            .zip(1..)
            .map(|(name, number)| Person { number, name: (*name).into(), was: Vec::new() })
            .collect();
        it.now.locks = locks;
        keep(&store, it);
        let mut known = Known::default();
        known.kept = kept;
        (folder, store, known)
    }

    #[test]
    fn only_who_is_on_a_plan_answers_it() {
        let (_folder, store, _) = town(vec![on("sea", 2), on("rain", ME)]);
        let said = |plan: &str| not_taken(&store.plan("Town", plan).unwrap()).map_err(|it| it.to_string());
        assert_eq!(said("sea"), Err("Ana is on this plan.".into()));
        assert_eq!(said("rain"), Ok(()));
    }

    #[test]
    fn a_note_belongs_to_whoever_tests_it() {
        let (_folder, store, mut known) = town(vec![on("sea", 2)]);
        let note = store.plan("Town", "sea").unwrap().plan.steps().next().unwrap().note.clone();
        let said = |note: &str| note_not_taken(&store, "Town", note).map_err(|it| it.to_string());
        assert_eq!(said(&note), Err("Ana is testing this, in \"The sea\".".into()));
        assert_eq!(said("another"), Ok(()));
        known.kept.shared[0].now.locks.clear();
        keep(&store, &known.kept.shared[0]);
        assert_eq!(said(&note), Ok(()));
    }

    #[test]
    fn a_round_that_began_before_you_started_a_plan_doesnt_know_it() {
        let (_folder, store, mut known) = town(vec![on("sea", 2)]);
        let begun = Instant::now();
        // You start one while it goes on, and it still says how it was before.
        let yours = vec![on("sea", 2), on("rain", ME)];
        known.locked.insert("Town".into(), Instant::now());
        assert!(learn(&store, &mut known, "Town", begun, yours.clone()));
        assert_eq!(known.kept.shared[0].now.locks, yours);
        assert!(store.plan("Town", "rain").unwrap().is_mine());
        // The next one knows it.
        known.kept.shared[0].now.locks = vec![on("rain", 2)];
        assert!(learn(&store, &mut known, "Town", Instant::now(), yours));
        let plan = store.plan("Town", "rain").unwrap();
        assert!(plan.is_taken() && plan.held.is_some_and(|held| held.lost && held.name == "Ana"));
        assert!(!learn(&store, &mut known, "Town", Instant::now(), Vec::new()), "it's no news");
    }
}
