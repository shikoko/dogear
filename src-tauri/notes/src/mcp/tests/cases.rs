use super::*;
use crate::case_labels::CaseLabels;
use crate::case_results::State;

const BREAD: &str = "# Buy a loaf\nCase: buy-a-loaf\nType: Quest\nPart: Shops\nAbout: Ana\nPage: bakery\n\n- Go to the bakery \
                     [id: there]\n  There: `go bakery`\n- Buy a loaf\n  See: Ana wraps it\n";
const LAMP: &str = "# Light the lamp\nCase: lamp\nType: Quest\nPart: Lamps\nPage: lamp\n\n- Light it [id: light]\n";

fn agent() -> Agent {
    let mut agent = Agent::new();
    agent.note("Town", "No bread", 0.0);
    agent
}

fn send(agent: &Agent, texts: &[&str], types: &[&str], parts: &[&str]) -> (bool, String) {
    let cases: Vec<_> = texts.iter().map(|text| json!({ "text": text })).collect();
    agent.call("send_cases", json!({ "project": "Town", "cases": cases, "new_types": types, "new_parts": parts }))
}

/// Two of them, in a project with a wiki.
fn with_two() -> Agent {
    let agent = agent();
    for name in ["bakery", "lamp", "well"] {
        let page = format!("# The {name}\nPage: {name}\nKind: Places\n\nIt's there.\n");
        agent.store.put_page("Town", &page, &[], Local::now()).unwrap();
    }
    let (fine, words) = send(&agent, &[BREAD, LAMP], &["Quest"], &["Shops", "Lamps"]);
    assert!(fine, "{words}");
    agent
}

fn say(agent: &Agent, verdict: Verdict) -> String {
    let plan = agent.store.test_cases("Town", &["buy-a-loaf".into()], "0.5.1", Local::now()).unwrap();
    for step in plan.plan.steps() {
        agent.store.answer_step("Town", &plan.name, &step.key, Some((verdict, "Sold out")), true).unwrap();
    }
    plan.name
}

#[test]
fn an_agent_sends_them_and_the_bad_ones_dont_hold_up_the_others() {
    let agent = agent();
    let (fine, words) = send(&agent, &[BREAD, "# A\nCase: a\n\n- Look"], &[], &[]);
    assert!(!fine);
    for part in [
        "None of the 2",
        "`buy-a-loaf`:",
        "\"Quest\" isn't one of the project's types",
        "`new_types`",
        "Say its \"Type:\"",
    ] {
        assert!(words.contains(part), "{part}\n{words}");
    }
    // Without a wiki there's nothing that its page could be.
    let (fine, words) = send(&agent, &[BREAD, LAMP], &["quest"], &["shops", "lamps"]);
    assert!(!fine && words.contains("The wiki has no page called `bakery`"), "{words}");
    let (bread, lamp) = (BREAD.replace("Page: bakery\n", ""), LAMP.replace("Page: lamp\n", ""));
    let (fine, words) = send(&agent, &[&bread, &lamp, &bread], &["quest"], &["shops", "lamps"]);
    assert!(fine, "{words}");
    for part in ["1 of the 3", "the same `Case:`", "- New: `buy-a-loaf`, `lamp`"] {
        assert!(words.contains(part), "{part}\n{words}");
    }
    let (fine, words) = send(&agent, &[&bread.replace("Type: Quest", "Type: quests")], &[], &[]);
    assert!(fine && words.contains("- Changed, with their history: `buy-a-loaf`"), "{words}");
    assert_eq!(agent.store.case("Town", "buy-a-loaf").unwrap().about.sort, "Quest");
    assert!(!agent.call("send_cases", json!({ "project": "Nowhere", "cases": [{ "text": BREAD }] })).0);
}

#[test]
fn it_lists_them_by_their_labels_and_how_they_stand() {
    let agent = with_two();
    say(&agent, Verdict::Done);
    let list = |with: Value| {
        let mut asked = json!({ "project": "Town" });
        asked.as_object_mut().unwrap().extend(with.as_object().unwrap().clone());
        agent.call("list_cases", asked)
    };
    let (fine, words) = list(json!({}));
    let today = Local::now().format("%Y-%m-%d");
    assert!(fine, "{words}");
    for part in [
        "Town has 2 test cases. 1 never tested, 1 passed.",
        "\n\nQuest:\n- `buy-a-loaf`: Buy a loaf, passed, last worked in 0.5.1",
        &format!("on {today}. Part: Shops, about Ana, page `bakery`."),
        "- `lamp`: Light the lamp, never tested. Part: Lamps, page `lamp`.",
        "Types: Quest. Parts: Lamps, Shops.",
        "Pages of the wiki without a test case: `well`.",
    ] {
        assert!(words.contains(part), "{part}\n{words}");
    }
    for (with, name) in [
        (json!({ "state": "passed" }), "buy-a-loaf"),
        (json!({ "state": "never_tested" }), "lamp"),
        (json!({ "part": "lamp" }), "lamp"),
        (json!({ "about": "ana" }), "buy-a-loaf"),
        (json!({ "page": "Bakery" }), "buy-a-loaf"),
        (json!({ "worked_in": "0.5.1" }), "buy-a-loaf"),
        (json!({ "type": "Quest", "state": "never_tested" }), "lamp"),
    ] {
        let words = list(with.clone()).1;
        assert!(
            words.contains("1 of the 2 test cases of Town fit") && words.contains(&format!("- `{name}`:")),
            "{with}\n{words}"
        );
    }
}

#[test]
fn a_mark_to_test_again_has_a_reason_and_goes_when_its_tested() {
    let agent = with_two();
    say(&agent, Verdict::Done);
    let mark =
        |why: &str| agent.call("test_again", json!({ "project": "Town", "cases": ["buy-a-loaf", "lamp"], "why": why }));
    let (fine, words) = mark("The prices are new");
    assert!(fine && words.contains("test again: \"The prices are new\", last worked in 0.5.1"), "{words}");
    assert!(words.contains("never tested, and marked"), "{words}");
    assert!(mark("").1.contains("passed, last worked in 0.5.1"));
    mark("The prices are new");
    say(&agent, Verdict::Wrong);
    let (fine, words) = agent.call("read_case", json!({ "project": "Town", "case": "buy-a-loaf" }));
    assert!(fine, "{words}");
    for part in [
        "The test case `buy-a-loaf` of Town: failed in 0.5.1, last worked in 0.5.1",
        "- Failed in 0.5.1",
        "tested again: \"The prices are new\"\n  - Go to the bakery: \"Sold out\"",
        "- Passed in 0.5.1",
        "Its text:\n\n# Buy a loaf\nCase: buy-a-loaf",
    ] {
        assert!(words.contains(part), "{part}\n{words}");
    }
    assert!(!agent.call("test_again", json!({ "project": "Town", "cases": ["nobody"], "why": "x" })).0);
}

#[test]
fn labels_that_the_person_chose_stay() {
    let agent = with_two();
    let yours = CaseLabels { part: Some("Lamps".into()), ..CaseLabels::default() };
    agent.store.label_case("Town", "buy-a-loaf", &yours).unwrap();
    let label = |cases: Value, types: Value| {
        agent.call("label_cases", json!({ "project": "Town", "cases": cases, "new_types": types }))
    };
    let (fine, words) = label(
        json!([{ "case": "buy-a-loaf", "type": "Errand", "part": "Lamps" }, { "case": "lamp", "pages": ["nowhere"] }]),
        json!(["Errand"]),
    );
    assert!(fine, "{words}");
    for part in ["1 test case is labelled.", "- `buy-a-loaf`: part", "- `lamp`: The wiki has no page called `nowhere`"]
    {
        assert!(words.contains(part), "{part}\n{words}");
    }
    let about = agent.store.case("Town", "buy-a-loaf").unwrap().about;
    assert_eq!((about.sort.as_str(), about.part.as_str()), ("Errand", "Lamps"));
    assert!(!label(json!([{ "case": "lamp", "type": "Walk" }]), json!([])).0);
    assert!(!label(json!([{ "case": "lamp" }]), json!([])).0);
}

#[test]
fn steps_of_a_plan_become_one_with_what_the_person_said() {
    let mut agent = with_two();
    let note = agent.note("Town", "Dark", 0.0);
    let note = note.split('/').next_back().unwrap();
    let plan = format!(
        "# Lamps\nVersion: 0.4.9\n\n## Walk\n- Go to the lamp [id: go]\n  There: `go lamp`\n- It's lit [note: {note}] [id: lit]\n  \
         See: Light [page: old]\n- Tell me it's done\n"
    );
    let plan = agent.store.add_plan("Town", &plan, Local::now()).unwrap().name;
    agent.store.answer_step("Town", &plan, "go", Some((Verdict::Done, "")), true).unwrap();
    let keep = |text: &str, steps: Value| {
        let case = json!({ "text": text, "from_plan": plan, "steps": steps });
        agent.call("send_cases", json!({ "project": "Town", "cases": [case] }))
    };
    let top = "# The lamp is lit\nCase: lamp-is-lit\nType: Quest\nPart: Lamps\nPage: lamp";
    let (fine, words) = keep(top, json!([]));
    assert!(!fine && words.contains("no stops"), "{words}");
    assert!(keep(top, json!(["nothing"])).1.contains("has no step called"));
    let (fine, words) = keep(top, json!(["go", "lit"]));
    assert!(fine, "{words}");
    let case = agent.store.case("Town", "lamp-is-lit").unwrap();
    assert_eq!(case.state, State::Never, "one of them has no answer");
    let text = agent.store.case_text("Town", "lamp-is-lit").unwrap();
    assert!(
        text.ends_with(
            "Page: lamp\n\n- Go to the lamp [id: go]\n  There: `go lamp`\n- It's lit [id: lit]\n  See: Light\n"
        ),
        "{text}"
    );
    let (fine, words) = keep(top, json!(["go"]));
    assert!(fine, "{words}");
    let case = agent.store.case("Town", "lamp-is-lit").unwrap();
    assert_eq!((case.state, case.worked.unwrap().version.as_str()), (State::Passed, "0.4.9"));
}

#[test]
fn a_page_that_changed_says_which_ones_it_has() {
    let agent = with_two();
    let change = |changed: &str| {
        agent
            .call("change_page", json!({ "project": "Town", "page": "bakery", "changed": changed, "version": "0.5.2" }))
    };
    let (fine, words) = change("Bread costs more");
    assert!(fine, "{words}");
    for part in ["The test cases of this page:\n- `buy-a-loaf`: Buy a loaf, never tested", "call `test_again`"] {
        assert!(words.contains(part), "{part}\n{words}");
    }
    // The same words again only mend something.
    assert!(!change("Bread costs more").1.contains("test cases"));
    let page = "# The bakery\nPage: bakery\nKind: Places\nChanged: It's closed on Sundays\n\nIt's there.\n";
    let (_, words) = agent.call("send_pages", json!({ "project": "Town", "pages": [page] }));
    assert!(words.contains("- `buy-a-loaf`: Buy a loaf"), "{words}");
    let (_, words) = agent.call("list_pages", json!({ "project": "Town" }));
    assert!(
        words.contains("- `bakery`: The bakery, 1 test case") && words.contains("without a test case: `well`"),
        "{words}"
    );
    let (_, words) = agent.call("read_page", json!({ "project": "Town", "page": "bakery" }));
    assert!(words.contains("Its test cases:\n- `buy-a-loaf`"), "{words}");
}

#[test]
fn one_thats_taken_out_keeps_its_history() {
    let agent = with_two();
    say(&agent, Verdict::Done);
    let (fine, words) = agent.call("remove_case", json!({ "project": "Town", "case": "buy-a-loaf" }));
    assert!(fine && words.contains("in the archive with its history"), "{words}");
    let (_, words) = agent.call("list_cases", json!({ "project": "Town" }));
    assert!(words.contains("has 1 test case.") && words.contains("In the archive: `buy-a-loaf`"), "{words}");
    send(&agent, &[BREAD], &[], &["Shops"]);
    assert_eq!(agent.store.case("Town", "buy-a-loaf").unwrap().results.len(), 1);
}

#[test]
fn the_results_of_a_plan_say_which_one_each_part_is() {
    let agent = with_two();
    let plan = say(&agent, Verdict::Wrong);
    let (_, words) = agent.call("read_results", json!({ "project": "Town", "plan": plan }));
    assert!(words.contains("Buy a loaf (test case `buy-a-loaf`):\n- Wrong: Go to the bakery"), "{words}");
}
