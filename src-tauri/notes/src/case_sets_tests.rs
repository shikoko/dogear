use super::*;
use crate::note::Note;
use crate::plan_answers::Verdict;

pub(crate) const BREAD: &str = "# Buy a loaf from the baker\nCase: buy-a-loaf\nType: Quest\nPart: Shops\nAbout: Ana\n\
                                Page: bakery, ana\n\nShe sells one a day.\n\n- Go to the bakery [id: there]\n  \
                                There: `go bakery`\n- Buy a loaf\n  Do: Make it morning: `day 09:00`\n  \
                                See: Ana wraps it\n";
const LAMP: &str =
    "# Light the lamp\nCase: lamp\nType: quest\nPart: Lamps\n\n- Light it [id: light]\n- Look [page: old-lamp]\n";

pub(crate) fn store() -> (tempfile::TempDir, Store) {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::new(folder.path().to_path_buf());
    for text in [BREAD, LAMP] {
        assert!(store.put_case("Town", text, None, Local::now()).unwrap());
    }
    (folder, store)
}

fn test(store: &Store, names: &[&str], version: &str) -> ListedPlan {
    let names: Vec<_> = names.iter().map(|name| (*name).to_string()).collect();
    store.test_cases("Town", &names, version, Local::now()).unwrap()
}

#[test]
fn a_set_is_a_plan_with_a_part_for_each() {
    let (_folder, store) = store();
    let set = test(&store, &["buy-a-loaf", "lamp"], "0.5.1");
    assert_eq!((set.plan.title.as_str(), set.plan.version.as_str()), ("Quest: 2 test cases", "0.5.1"));
    let parts: Vec<_> =
        set.plan.sections.iter().map(|it| (it.name.as_str(), it.case.as_str(), it.about.as_str())).collect();
    assert_eq!(
        parts,
        [("Buy a loaf from the baker", "buy-a-loaf", "She sells one a day."), ("Light the lamp", "lamp", "")]
    );
    let steps: Vec<_> =
        set.plan.steps().map(|step| (step.key.as_str(), step.page.as_str(), step.parts.len())).collect();
    assert_eq!(
        steps,
        [
            ("buy-a-loaf/there", "bakery", 1),
            ("buy-a-loaf/buy a loaf", "bakery", 2),
            ("lamp/light", "", 0),
            ("lamp/look", "old-lamp", 0)
        ]
    );
    assert!(set.plan.sections.iter().all(Section::is_of_a_case));
    assert!(store.check_plan("Town", &fs::read_to_string(&set.file).unwrap()).is_empty());
    assert_eq!(test(&store, &["lamp"], "").plan.title, "Light the lamp");
    assert!(store.test_cases("Town", &[], "", Local::now()).is_err());
    assert!(store.test_cases("Town", &["nobody".into()], "", Local::now()).is_err());
}

#[test]
fn the_same_ones_go_on_until_theyre_done_or_the_version_is_another() {
    let (_folder, store) = store();
    let first = test(&store, &["buy-a-loaf", "lamp"], "0.5.1").name;
    assert_eq!(test(&store, &["lamp", "buy-a-loaf"], "0.5.1").name, first);
    assert_ne!(test(&store, &["lamp"], "0.5.1").name, first);
    assert_ne!(test(&store, &["lamp", "buy-a-loaf"], "0.5.2").name, first);
    store.end_plan("Town", &first, true).unwrap();
    assert_ne!(test(&store, &["buy-a-loaf", "lamp"], "0.5.1").name, first);
}

#[test]
fn a_change_reaches_the_plans_where_you_havent_begun_with_it() {
    let (_folder, store) = store();
    let set = test(&store, &["buy-a-loaf", "lamp"], "0.5.1");
    store.answer_step("Town", &set.name, "lamp/light", Some((Verdict::Done, "")), true).unwrap();
    let now = || store.plan("Town", &set.name).unwrap();
    store.put_case("Town", &BREAD.replace("- Buy a loaf\n", "- Buy two\n- Pay\n"), None, Local::now()).unwrap();
    store.put_case("Town", &LAMP.replace("- Look", "- Look up"), None, Local::now()).unwrap();
    let keys: Vec<_> = now().plan.steps().map(|step| step.key.clone()).collect();
    assert_eq!(keys, ["buy-a-loaf/there", "buy-a-loaf/buy two", "buy-a-loaf/pay", "lamp/light", "lamp/look"]);
    assert!(now().answers.contains_key("lamp/light"));
    assert_eq!(store.begun_with("Town", "lamp").len(), 1);
    assert!(store.begun_with("Town", "buy-a-loaf").is_empty());
    // A note you made there is enough to have begun.
    let note = Note { text: "No bread".into(), ..Note::default() };
    store.note_at("Town", &set.name, "buy-a-loaf/pay", &note, Local::now()).unwrap();
    store.put_case("Town", BREAD, None, Local::now()).unwrap();
    assert!(now().step("buy-a-loaf/pay").is_some());
}
