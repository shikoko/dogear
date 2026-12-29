use super::*;

use chrono::Local;

use crate::plan_answers::Verdict;

fn town(plan: &str, shared: bool) -> (tempfile::TempDir, Store) {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::new(folder.path().to_path_buf());
    if shared {
        let names = [(1, "Bogdan".to_string()), (2, "Ana".into())].into();
        store.keep_who("Town", Who { me: 1, names, ..Who::default() }).unwrap();
    }
    store.add_plan("Town", plan, Local::now()).unwrap();
    (folder, store)
}

fn plan(who: &str) -> String {
    format!("# The walk\nBranch: walk\n{who}\nIt's about how the walk looks.\n\n- Look\n")
}

#[test]
fn the_agent_says_who_tests_it_and_a_person_can_choose_somebody_else() {
    let ana = || Testers::One(Somebody { number: 2, name: "Ana".into() });
    for (words, who) in
        [("", Testers::Anyone), ("For: Ana", ana()), ("**For:** ana", ana()), ("For: Everyone", Testers::Everyone)]
    {
        let (_folder, store) = town(&plan(words), true);
        let read = store.plan("Town", "walk").unwrap();
        assert_eq!(
            (read.testers, read.plan.sections[0].about.as_str()),
            (who, "It's about how the walk looks."),
            "{words}"
        );
    }
    let (_folder, store) = town(&plan("For: Ana"), true);
    let testers = || store.plan("Town", "walk").unwrap().testers;
    store.set_testers("Town", "walk", "everyone").unwrap();
    assert_eq!(testers(), Testers::Everyone);
    store.set_testers("Town", "walk", "anyone").unwrap();
    assert_eq!(testers(), Testers::Anyone);
    store.set_testers("Town", "walk", "2").unwrap();
    assert_eq!(testers(), ana());
    assert!(store.set_testers("Town", "walk", "7").is_err());
    store.answer_step("Town", "walk", "look", Some((Verdict::Done, "")), true).unwrap();
    assert!(store.set_testers("Town", "walk", "everyone").is_err());
}

#[test]
fn a_project_of_your_own_has_only_you() {
    let (_folder, store) = town(&plan("For: everyone"), false);
    let read = store.plan("Town", "walk").unwrap();
    assert!(read.testers == Testers::Anyone && read.each.is_none());
}

#[test]
fn the_agent_hears_who_else_tests_it() {
    let said = |words: &str, shared| {
        let (_folder, store) = town(&plan(words), shared);
        about(&store.plan("Town", "walk").unwrap(), &store.who("Town"))
    };
    assert!(said("", true).contains("Bogdan and Ana test this project.") && said("", true).contains("`For: Ana`"));
    assert!(said("For: everyone", true).contains("whose answer counts"));
    assert_eq!([said("For: Ana", true), said("", false), said("For: everyone", false)], [""; 3]);
}

#[test]
fn the_agent_hears_that_nobody_is_called_that() {
    let (_folder, store) = town(&plan(""), true);
    let mistakes = |who: &str| store.check_plan("Town", &plan(who));
    assert_eq!(mistakes("For: Ana"), []);
    let words = "There's nobody called \"Tom\" in this project. Write `For: Bogdan`, `For: Ana` or `For: everyone`, or leave the \
                 line out.";
    assert_eq!(mistakes("For: Tom"), [Mistake { line: 3, words: words.into() }]);
}
