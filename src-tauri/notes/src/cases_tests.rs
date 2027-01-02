use super::*;
use crate::case_sets::tests::{BREAD, store};
use crate::plan_answers::Verdict;

#[test]
fn a_test_case_keeps_its_history_when_its_written_again() {
    let (_folder, store) = store();
    let set = store.test_cases("Town", &["buy-a-loaf".into()], "0.5.1", Local::now()).unwrap();
    for key in ["buy-a-loaf/there", "buy-a-loaf/buy a loaf"] {
        store.answer_step("Town", &set.name, key, Some((Verdict::Done, "")), true).unwrap();
    }
    let new = BREAD.replace("# Buy a loaf", "# Buy bread").replace("Type: Quest", "Type: Errand");
    assert!(!store.put_case("Town", &new, None, Local::now()).unwrap());
    let case = store.case("Town", "buy-a-loaf").unwrap();
    assert_eq!(
        (case.title.as_str(), case.about.sort.as_str(), case.state),
        ("Buy bread from the baker", "Errand", State::Passed)
    );
    assert_eq!(case.worked.unwrap().version, "0.5.1");
    assert_eq!(case.results.len(), 1);
}

#[test]
fn one_has_to_be_tested_again_until_it_is() {
    let (_folder, store) = store();
    let stands = || {
        let case = store.case("Town", "buy-a-loaf").unwrap();
        (case.state, case.why)
    };
    let pass = || {
        let set = store.test_cases("Town", &["buy-a-loaf".into()], "0.5.1", Local::now()).unwrap();
        for step in &set.plan.sections[0].steps {
            store.answer_step("Town", &set.name, &step.key, Some((Verdict::Done, "")), true).unwrap();
        }
    };
    assert_eq!(stands(), (State::Never, String::new()));
    pass();
    assert_eq!(stands(), (State::Passed, String::new()));
    store.test_case_again("Town", "buy-a-loaf", " The prices\nare new ", Local::now()).unwrap();
    assert_eq!(stands(), (State::Again, "The prices are new".into()));
    store.test_case_again("Town", "buy-a-loaf", "", Local::now()).unwrap();
    assert_eq!(stands(), (State::Passed, String::new()));
    store.test_case_again("Town", "buy-a-loaf", "The prices are new", Local::now()).unwrap();
    pass();
    assert_eq!(stands(), (State::Passed, String::new()));
    let results = store.case("Town", "buy-a-loaf").unwrap().results;
    assert_eq!(results.iter().map(|it| it.why.as_str()).collect::<Vec<_>>(), ["The prices are new", ""]);
}

#[test]
fn one_in_the_archive_comes_back_when_its_sent_again() {
    let (_folder, store) = store();
    store.archive_case("Town", "buy-a-loaf", Some(Local::now())).unwrap();
    assert!(store.case("Town", "buy-a-loaf").unwrap().archived);
    assert!(!store.case_names("Town").contains("buy-a-loaf"));
    store.put_case("Town", BREAD, None, Local::now()).unwrap();
    assert!(!store.case("Town", "buy-a-loaf").unwrap().archived);
}

#[test]
fn a_history_that_cant_be_read_is_never_written_over() {
    let (_folder, store) = store();
    let about = store.cases_folder("Town").join("buy-a-loaf.json");
    fs::write(&about, "{ not this").unwrap();
    assert!(store.case("Town", "buy-a-loaf").unwrap().unreadable.contains("couldn't be read"));
    assert!(store.put_case("Town", BREAD, None, Local::now()).is_err());
    assert!(store.test_case_again("Town", "buy-a-loaf", "New", Local::now()).is_err());
    assert_eq!(fs::read_to_string(&about).unwrap(), "{ not this");
}

#[test]
fn a_name_is_only_a_name() {
    let (_folder, store) = store();
    for name in ["", "..", "../plans/a", "con", "nobody"] {
        assert!(store.case("Town", name).is_err(), "{name}");
    }
    assert!(store.put_case("Town", "# A\nCase: a/b\n\n- Look\n", None, Local::now()).is_err());
}

#[test]
fn a_later_dogear_can_keep_more_about_it() {
    let (_folder, store) = store();
    let about = store.cases_folder("Town").join("buy-a-loaf.json");
    fs::write(
        &about,
        r#"{"at":"","runs":[1],"results":[{"passed":true,"version":"0.4","at":"2026-12-01T10:00:00+00:00"}]}"#,
    )
    .unwrap();
    store.test_case_again("Town", "buy-a-loaf", "New", Local::now()).unwrap();
    let text = fs::read_to_string(&about).unwrap();
    assert!(text.contains("\"runs\"") && text.contains("\"again\""), "{text}");
    assert_eq!(store.case("Town", "buy-a-loaf").unwrap().worked.unwrap().version, "0.4");
}

#[test]
fn what_two_computers_know_about_one_is_put_together() {
    let tested = |plan: &str, turn: usize, by: u32, at: &str, passed: bool| {
        let at = format!("2026-12-31T{at}:00+00:00");
        Tested { passed, at, plan: plan.into(), turn, by, ..Tested::default() }
    };
    let with = |results: Vec<Tested>, part: Option<&str>, again: Option<&str>| {
        let yours = CaseLabels { part: part.map(Into::into), ..CaseLabels::default() };
        let again = again.map(|why| Again { why: why.into(), at: "2026-12-31T12:00:00+00:00".into() });
        serde_json::to_string(&Kept { results, yours, again, ..Kept::default() }).unwrap()
    };
    let first = tested("a", 0, 1, "10:00", true);
    let before = with(vec![first.clone()], None, None);
    let here = with(vec![first.clone(), tested("b", 0, 1, "11:30", false)], Some("Shops"), Some("New prices"));
    let there = with(vec![first.clone(), tested("b", 0, 2, "11:00", true)], None, None);
    let now: Kept = serde_json::from_str(&both(&before, &here, &there).unwrap()).unwrap();
    assert_eq!(now.results.iter().map(|it| (it.by, it.passed)).collect::<Vec<_>>(), [(1, true), (2, true), (1, false)]);
    assert_eq!((now.yours.part.unwrap().as_str(), now.again.unwrap().why.as_str()), ("Shops", "New prices"));
    // Taken back there, and changed here.
    let now: Kept = serde_json::from_str(&both(&before, &here, &with(vec![], None, None)).unwrap()).unwrap();
    assert_eq!(now.results.len(), 1);
}
