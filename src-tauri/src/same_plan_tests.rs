use chrono::Local;

use super::*;
use crate::plan_answers::Verdict;
use crate::step_box::tests::over;
use crate::store::Store;

fn on(pending: &Pending) -> (&str, &str) {
    pending.step.as_ref().map(|step| (step.plan.as_str(), step.key.as_str())).unwrap()
}

/// A project with these plans, which have two steps each. The first one is the one you're on.
fn town(plans: &[&str]) -> (tempfile::TempDir, Store) {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::new(folder.path().to_path_buf());
    for plan in plans {
        store.add_plan("Town", &format!("# {plan}\nBranch: {plan}\n- One\n- Two"), Local::now()).unwrap();
    }
    store.go_to_step("Town", plans[0], "one").unwrap();
    (folder, store)
}

#[test]
fn the_notebook_only_hears_of_a_plan_that_it_isnt_on() {
    let mut now = SamePlan { on: ("Town".into(), "sea".into()), ..SamePlan::default() };
    assert!(!now.box_shows(1, "Town", "sea"), "the notebook is there");
    assert!(now.box_went("Town", "rain"), "you went on in the box");
    assert_eq!(now.in_box(), InBox { project: "Town".into(), plan: "rain".into(), times: 1 });
    assert!(!now.box_shows(1, "Town", "rain"), "it knows already");
    // The notebook goes to a plan that isn't for this box, and the box reads its own again.
    now.on = ("Paint".into(), "red".into());
    assert!(!now.box_shows(1, "Town", "rain"));
    assert!(now.box_shows(2, "Town", "rain"), "you opened the box again");
    assert_eq!(now.in_box().times, 2);
}

#[test]
fn the_box_goes_along_to_a_plan_thats_yours_to_test() {
    let (_folder, store) = town(&["sea", "rain", "snow"]);
    let mut pending = over(&store, Some("Town"));
    pending.offline = true;
    assert_eq!(on(&pending), ("sea", "one"));
    let mut goes = |name: &str| {
        take_along(&mut pending, store.plan("Town", name).unwrap());
        (on(&pending).0.to_string(), pending.offline)
    };
    assert_eq!(goes("sea"), ("sea".into(), true), "it's the same one");
    assert_eq!(goes("rain"), ("rain".into(), false));
    store.end_plan("Town", "snow", true).unwrap();
    assert_eq!(goes("snow").0, "rain", "that one is over");
    store.answer_step("Town", "sea", "one", Some((Verdict::Done, "")), true).unwrap();
    goes("sea");
    assert_eq!(on(&pending), ("sea", "two"));
}

#[test]
fn the_box_stays_with_its_own_apps_plans() {
    let (_folder, store) = town(&["sea"]);
    store.add_plan("Paint", "# red\nBranch: red\n- Look", Local::now()).unwrap();
    let goes = |over_app: Option<&str>| {
        let mut pending = over(&store, over_app);
        pending.step = Some(OnStep::of(store.plan("Town", "sea").unwrap()));
        take_along(&mut pending, store.plan("Paint", "red").unwrap());
        on(&pending).0.to_string()
    };
    assert_eq!(goes(Some("Town")), "sea");
    assert_eq!([goes(Some("Paint")), goes(Some("Lantern")), goes(None)], ["red", "red", "red"]);
}

#[test]
fn coming_back_from_a_note_shows_the_plan_that_the_notebook_went_to() {
    let (folder, store) = town(&["sea", "rain"]);
    let dogear = Dogear::open(folder.path().to_path_buf());
    *lock(&dogear.pending) = Some(over(&store, Some("Town")));
    back_in_box(&dogear);
    assert_eq!(on(lock(&dogear.pending).as_ref().unwrap()).0, "sea", "nothing went anywhere");
    lock(&dogear.same_plan).on = ("Town".into(), "rain".into());
    back_in_box(&dogear);
    assert_eq!(on(lock(&dogear.pending).as_ref().unwrap()).0, "rain");
}
