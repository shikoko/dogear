use super::*;
use crate::case_sets::tests::store;
use crate::note::Note;

const THERE: &str = "buy-a-loaf/there";
const BUY: &str = "buy-a-loaf/buy a loaf";

fn begin(store: &Store) -> String {
    let names = ["buy-a-loaf".to_string(), "lamp".to_string()];
    store.test_cases("Town", &names, "0.5.1", Local::now()).unwrap().name
}

fn say(store: &Store, plan: &str, key: &str, verdict: Option<Verdict>) {
    store.answer_step("Town", plan, key, verdict.map(|verdict| (verdict, "")), true).unwrap();
}

/// Each time it was tested, the oldest first, and where it stands.
fn history(store: &Store) -> (Vec<(bool, usize)>, State) {
    let case = store.case("Town", "buy-a-loaf").unwrap();
    (case.results.iter().rev().map(|it| (it.passed, it.wrong.len())).collect(), case.state)
}

fn wrong(store: &Store, plan: &str, key: &str) -> String {
    let note = Note { text: "No bread".into(), ..Note::default() };
    match store.wrong_at("Town", plan, key, &note, Local::now()).unwrap() {
        crate::plan_said::Wrong::New(note) => note.id,
        crate::plan_said::Wrong::SentBack(id) => id,
    }
}

fn to_check(store: &Store, id: &str) {
    store.change("Town", id, |note| (note.status, note.fix) = (Status::Check, "Baked some".into())).unwrap();
}

#[test]
fn its_fine_once_every_step_is() {
    let (_folder, store) = store();
    let plan = begin(&store);
    say(&store, &plan, THERE, Some(Verdict::Done));
    assert_eq!(history(&store), (vec![], State::Never));
    say(&store, &plan, BUY, Some(Verdict::Done));
    assert_eq!(history(&store), (vec![(true, 0)], State::Passed));
    let first = store.case("Town", "buy-a-loaf").unwrap().results.remove(0);
    assert_eq!((first.version.as_str(), first.plan.as_str()), ("0.5.1", plan.as_str()));
    // Going on with the others changes nothing in it.
    say(&store, &plan, "lamp/light", Some(Verdict::Done));
    assert_eq!(store.case("Town", "buy-a-loaf").unwrap().results, [first]);
    assert_eq!(store.case("Town", "lamp").unwrap().state, State::Never);
    // You pressed the wrong one.
    say(&store, &plan, BUY, None);
    assert_eq!(history(&store), (vec![], State::Never));
}

#[test]
fn one_wrong_step_is_enough_and_its_fix_has_to_be_tested() {
    let (_folder, store) = store();
    let plan = begin(&store);
    let note = wrong(&store, &plan, THERE);
    assert_eq!(history(&store), (vec![(false, 1)], State::Failed));
    let case = store.case("Town", "buy-a-loaf").unwrap();
    let last = &case.results[0];
    assert_eq!((last.wrong[0].step.as_str(), last.wrong[0].text.as_str()), ("Go to the bakery", "No bread"));
    assert_eq!((&last.notes, &last.wrong[0].notes), (&vec![note.clone()], &vec![note.clone()]));

    to_check(&store, &note);
    let case = store.case("Town", "buy-a-loaf").unwrap();
    assert_eq!((case.state, case.why.as_str()), (State::Again, IS_TO_CHECK));
    // Looking at the plan isn't testing it.
    store.go_to_step("Town", &plan, THERE).unwrap();
    assert_eq!(history(&store).0, [(false, 1)]);
    say(&store, &plan, THERE, Some(Verdict::Done));
    assert_eq!(history(&store), (vec![(false, 1)], State::Again));
    say(&store, &plan, BUY, Some(Verdict::Done));
    assert_eq!(history(&store), (vec![(false, 1), (true, 0)], State::Passed));
    say(&store, &plan, BUY, None);
    assert_eq!(history(&store), (vec![(false, 1)], State::Again));
}

#[test]
fn every_time_it_went_wrong_stays() {
    let (_folder, store) = store();
    let plan = begin(&store);
    let (there, buy) = (wrong(&store, &plan, THERE), wrong(&store, &plan, BUY));
    assert_eq!(history(&store), (vec![(false, 2)], State::Failed));
    to_check(&store, &there);
    assert_eq!(history(&store).1, State::Failed, "the other one isn't fixed");
    say(&store, &plan, THERE, Some(Verdict::Done));
    assert_eq!(history(&store).0, [(false, 2), (false, 1)]);
    to_check(&store, &buy);
    say(&store, &plan, BUY, Some(Verdict::Done));
    assert_eq!(history(&store), (vec![(false, 2), (false, 1), (true, 0)], State::Passed));
    // Taken back, it's as it was before that.
    say(&store, &plan, BUY, None);
    assert_eq!(history(&store).0, [(false, 2), (false, 1)]);
    assert_eq!(wrong(&store, &plan, BUY), buy);
    assert_eq!(history(&store), (vec![(false, 2), (false, 1), (false, 1)], State::Failed));
}

#[test]
fn the_version_is_the_one_that_ran() {
    let (_folder, store) = store();
    let plan = begin(&store);
    let ran = on_pc::Ran { version: "0.5.2".into(), ..on_pc::Ran::default() };
    let all = [("Town".to_string(), on_pc::OnPc { ran: Some(ran), ..on_pc::OnPc::default() })];
    on_pc::save(store.root(), &all.into()).unwrap();
    for key in [THERE, BUY] {
        say(&store, &plan, key, Some(Verdict::Done));
    }
    assert_eq!(store.case("Town", "buy-a-loaf").unwrap().worked.unwrap().version, "0.5.2");
}

#[test]
fn a_plan_that_only_says_its_one_doesnt_count() {
    let (_folder, store) = store();
    let text = "# Bread\n\n## Bread\nCase: buy-a-loaf\n\n- Look\n";
    let plan = store.add_plan("Town", text, Local::now()).unwrap();
    assert_eq!(plan.plan.sections[0].case, "buy-a-loaf");
    say(&store, &plan.name, "look", Some(Verdict::Done));
    assert_eq!(history(&store), (vec![], State::Never));
}

#[test]
fn steps_of_a_plan_can_be_its_first_time() {
    let (_folder, store) = store();
    let plan = store.add_plan("Town", "# Bread\nVersion: 0.4.9\n- Bake\n- Sell\n- Eat\n", Local::now()).unwrap().name;
    let went = |keys: &[&str]| {
        let keys: Vec<_> = keys.iter().map(|key| (*key).to_string()).collect();
        store.result_in(&store.plan("Town", &plan).unwrap(), &keys)
    };
    assert_eq!(went(&["bake", "sell"]), None);
    say(&store, &plan, "bake", Some(Verdict::Done));
    assert_eq!(went(&["bake", "sell"]), None);
    let first = went(&["bake"]).unwrap();
    assert!(first.passed && first.version == "0.4.9" && !first.at.is_empty() && first.plan == plan);
    wrong(&store, &plan, "sell");
    assert!(!went(&["bake", "sell"]).unwrap().passed);
}
