use chrono::{DateTime, Local, TimeDelta};

use super::*;
use crate::plan_check::mistakes;

const PLAN: &str = "# Bread\nVersion: 0.4.12\n\n## Shop\n- Buy a loaf [id: loaf]\n  Do: `shop open`\n  Check: `bag count bread`: 3\n  \
                    See: The baker nods\n- Look up [id: up]\n  Check: that the lamp is lit\n";

fn now() -> DateTime<Local> {
    "2027-01-02T10:00:00Z".parse::<DateTime<chrono::Utc>>().unwrap().into()
}

#[test]
fn a_check_is_a_command_and_its_answer() {
    for (words, command, should) in [
        ("`bag count bread`: 3", "bag count bread", "3"),
        ("`shop state` = Open for business", "shop state", "Open for business"),
        ("`day`: `09:00`", "day", "09:00"),
    ] {
        assert_eq!(check_in(words), Some((command.into(), should.into())), "{words}");
    }
    for words in ["`bag count bread`", "`bag count bread` 3", "bag count bread: 3", "``: 3", "`bag`:", "that it's dark"]
    {
        assert_eq!(check_in(words), None, "{words}");
    }
    let plan = crate::plan::read(PLAN);
    let parts: Vec<_> = plan.steps().flat_map(|step| &step.parts).map(|part| (part.what, &part.text[..])).collect();
    let see = |words| (What::See, words);
    // One that isn't for Dogear is something for you to look at.
    assert_eq!(parts[1..], [(What::Check, "3"), see("The baker nods"), see("that the lamp is lit")]);
}

#[test]
fn its_writer_hears_what_it_has_to_be() {
    let found = mistakes(PLAN);
    assert_eq!(found.iter().map(|it| it.line).collect::<Vec<_>>(), [10]);
    assert!(found[0].words.contains("like Check: `bag count bread`: 3."), "{}", found[0].words);
    let below = mistakes("# A\n- Look\n  Check: `bag`: 3\n  apples\n- Stop: tell me\n  Check: `bag`: 3\n");
    let words: Vec<_> = below.iter().map(|it| &it.words[..]).collect();
    assert_eq!(words.len(), 2, "{words:?}");
    assert!(words[0].starts_with("All of it goes on the line with \"Check:\""));
    assert_eq!(words[1], "Only a step with something to do can have a `Check:`.");
}

#[test]
fn what_makes_no_difference_to_an_answer() {
    for (should, said) in
        [("3", "3.0"), ("3", " 3\n"), ("Open", "open."), ("In the  rain", "in the rain"), ("0.1", "0.10")]
    {
        assert!(is_right(should, said), "{should} {said}");
    }
    for (should, said) in [("3", "30"), ("3", ""), ("3", "3 loaves"), ("open", "not open"), ("0.4.1", "0.4.10")] {
        assert!(!is_right(should, said), "{should} {said}");
    }
}

#[test]
fn what_the_app_said_is_kept_and_told() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::new(root.path().into());
    let name = store.add_plan("Town", PLAN, now()).unwrap().name;
    let check = |said: &str, minutes: i64| {
        let now = now() + TimeDelta::minutes(minutes);
        store.keep_checked("Town", &name, ("loaf", "bag count bread", "3"), said, now).unwrap()
    };
    assert!(!check("2", 1));
    let words = |store: &Store| store.results("Town", Some(&name)).unwrap().text;
    assert!(words(&store).contains("Checked: `bag count bread` said 2, and it should say 3. That's wrong."));
    // It says nothing about the step itself.
    assert!(store.plan("Town", &name).unwrap().answers.is_empty());
    // Only the last time counts.
    assert!(check("3", 2));
    let plan = store.plan("Town", &name).unwrap();
    assert_eq!(plan.checked["loaf"].iter().map(|it| &it.said[..]).collect::<Vec<_>>(), ["3"]);
    assert!(words(&store).contains("Checked: `bag count bread` said 3, which is right."));
    // The agent wants another answer now, so nobody has checked that.
    store.add_plan("Town", &PLAN.replace(": 3", ": 4"), now()).unwrap();
    assert!(store.plan("Town", &name).unwrap().checked.is_empty());
}
