//! A round of testing in several plans, as an agent sends it and reads it.

use super::*;
use crate::plans::ListedPlan;

const PLACE: &str = "Round: The big build\nOrder: ";

fn plan(title: &str, order: u32, steps: &str) -> Value {
    json!({ "project": "Town", "plan": format!("# {title}\nBranch: big-build\n{PLACE}{order}\n\n{steps}") })
}

#[test]
fn a_round_is_sent_plan_by_plan_and_read_as_one() {
    let mut agent = Agent::new();
    agent.note("Town", "Too dark", 0.0);
    let send = |title: &str, order: u32, steps: &str| {
        let (worked, said) = agent.call("send_plan", plan(title, order, steps));
        assert!(worked, "{said}");
        said
    };
    let said = send("The sea at night", 1, "- Boats\n- Fish\n");
    assert!(said.contains("It's number 1 in the round \"The big build\" now. The round has one plan."), "{said}");
    send("The well", 2, "- Bucket\n- Water\n");
    let said = send("The baker", 2, "- Bread\n");
    let named = |title: &str| agent.store.plans().into_iter().find(|it| it.plan.title == title).unwrap().name;
    let [sea, well, baker] = ["The sea at night", "The well", "The baker"].map(named);
    assert!(said.contains(&format!("The round has 3 plans. `{well}` has that place too.")), "{said}");
    let change =
        |changes: Value| agent.call("change_plan", json!({ "project": "Town", "plan": baker, "changes": changes }));
    let (worked, said) = change(json!([{ "action": "round", "order": 3 }]));
    assert!(worked && said.contains("- It's number 3 in the round") && !said.contains("place too"), "{said}");
    let (worked, why) = change(json!([{ "action": "round", "order": "last" }]));
    assert!(!worked, "{why}");

    // Without a name it's the first one, until they do something in another.
    let read = |with: Value| agent.call("read_results", with).1;
    let newest = || read(json!({ "project": "Town" }));
    assert!(newest().contains("test plan \"The sea at night\""));
    for step in ["bucket", "water"] {
        agent.store.answer_step("Town", &well, step, Some((Verdict::Done, "")), true).unwrap();
    }
    let round = format!(
        "\nIt's in the round \"The big build\". They're done with 1 of its 3 plans, in this order:\n\
         - `{sea}`, The sea at night: 0 of 2 steps\n\
         - `{well}`, The well: 2 of 2 steps. This is the one above.\n\
         - `{baker}`, The baker: 0 of 1 steps\n"
    );
    let words = newest();
    assert!(words.contains(&round) && words.contains("It's number 2 in the round \"The big build\"."), "{words}");
    assert!(!words.contains("other plans"), "{words}");
    // What it hasn't read yet in another one is said.
    agent.store.answer_step("Town", &sea, "boats", Some((Verdict::Done, "")), true).unwrap();
    let words = read(json!({ "project": "Town", "plan": well }));
    assert!(words.contains("The sea at night: 1 of 2 steps. You haven't read 1 of the answers.\n"), "{words}");
    let wait = json!([{ "action": "not_ready", "reason": "a fix is being merged" }]);
    agent.call("change_plan", json!({ "project": "Town", "plan": baker, "changes": wait }));
    let words = read(json!({ "project": "Town", "plan": well }));
    assert!(words.contains("The baker: 0 of 1 steps, and it's marked as not ready\n"), "{words}");
}

#[test]
fn a_title_that_says_which_part_it_is_still_works_and_hears_of_rounds() {
    let mut agent = Agent::new();
    agent.note("Town", "Too dark", 0.0);
    let send = |part: u32| {
        let text = format!("# The harbour, part {part} of 2\nBranch: harbour\n\n- Look at {part}\n");
        agent.call("send_plan", json!({ "project": "Town", "plan": text })).1
    };
    assert!(send(1).contains("With the lines `Round:` and `Order:` under the title"));
    send(2);
    let plans = agent.store.plans_in_order();
    assert_eq!(plans.iter().map(ListedPlan::number).collect::<Vec<_>>(), [1, 2]);
    let words = agent.call("read_results", json!({ "project": "Town", "plan": plans[1].name })).1;
    assert!(words.ends_with(&format!("The other plans for Town, newest first: `{}`.", plans[0].name)), "{words}");
}

#[test]
fn a_whole_round_changes_in_one_call() {
    let mut agent = Agent::new();
    agent.note("Town", "Too dark", 0.0);
    for (order, title) in [(1, "Build it"), (2, "The well"), (3, "The baker")] {
        let (worked, said) = agent.call("send_plan", plan(title, order, "- Look [id: look]\n"));
        assert!(worked, "{said}");
    }
    let named = |title: &str| agent.store.plans().into_iter().find(|it| it.plan.title == title).unwrap();
    let [build, well, baker] = ["Build it", "The well", "The baker"].map(|title| named(title).name);
    agent.store.answer_step("Town", &well, "look", Some((Verdict::Done, "Deep")), true).unwrap();
    let change = |with: Value| {
        let mut asked = json!({ "project": "town", "round": "the big build" });
        asked.as_object_mut().unwrap().extend(with.as_object().unwrap().clone());
        agent.call("change_round", asked)
    };
    let (worked, said) =
        change(json!({ "version": "0.4.13", "not_ready": "a fix is being merged", "except": [build] }));
    let expected = format!(
        "Changed 2 plans of the round \"The big build\":\n\n\
         - The version is 0.4.13 now.\n\
         - They're marked as not ready: \"a fix is being merged\". The person sees that instead of the steps. Once they can \
         test them, call `change_round` with `ready`.\n\n\
         Left out, as you asked: `{build}`."
    );
    assert_eq!((worked, said.as_str()), (true, expected.as_str()));
    assert_eq!(named("The well").answers["look"].text, "Deep");
    let (worked, said) = change(json!({ "ready": true, "new_name": "Spring" }));
    assert!(worked && said.starts_with("Changed 3 plans of the round \"The big build\":\n\n- They're ready"), "{said}");
    let again = |with: Value| agent.call("change_round", with).1;
    let said = again(json!({ "project": "Town", "round": "Spring", "version": "0.4.13" }));
    assert!(said.contains("Changed one plan") && said.contains(&format!("already: `{well}`, `{baker}`.")), "{said}");
    let said = again(json!({ "project": "Town", "round": "Spring", "version": "0.4.13" }));
    assert!(said.starts_with("Nothing had to change in the round \"Spring\"."), "{said}");
    assert!(again(json!({ "project": "Town", "round": "Spring" })).starts_with("Say what to change in the round"));
    let both = json!({ "project": "Town", "round": "Spring", "ready": true, "not_ready": "it rains" });
    assert!(again(both).contains("can't be ready and `not_ready` at once"));
    // The plans it names would change.
    let misspelled = json!({ "project": "Town", "round": "Spring", "version": "0.5", "exclude": [build] });
    assert!(!agent.call("change_round", misspelled).0 && named("Build it").plan.version == "0.4.13");
}

#[test]
fn a_note_that_another_plan_of_the_round_has_isnt_said_to_be_missing() {
    let mut agent = Agent::new();
    let notes = ["The well is dry", "The bread is burnt"].map(|text| agent.note("Town", text, 0.0));
    let fixed: Vec<_> =
        notes.iter().map(|note| json!({ "note": note, "fix": "It's fixed", "why_no_after": "No screen" })).collect();
    let (worked, said) = agent.ready(&fixed, "big-build");
    assert!(worked, "{said}");
    let [well, bread] = notes.map(|note| note.strip_prefix("Town/").unwrap().to_string());
    let send = |title: &str, order: u32, steps: &str| agent.call("send_plan", plan(title, order, steps)).1;
    let said = send("The well", 1, &format!("- Draw water [note: {well}]\n"));
    let missing = "These notes wait for the person to check them, and no plan of the round has them yet.";
    assert!(said.contains(missing) && said.contains(&bread) && !said.contains(&well), "{said}");
    let said = send("The sea", 2, "- Boats\n");
    assert!(said.contains(&bread) && !said.contains(&well), "{said}");
    let said = send("The baker", 3, &format!("- Buy bread [note: {bread}]\n"));
    assert!(!said.contains("These notes wait"), "{said}");
    // The same when a step with a note goes: another plan can have it too.
    send("The square", 4, &format!("- Eat bread [id: eat] [note: {bread}]\n- Sit down [id: sit]\n"));
    let square = agent.store.plans().into_iter().find(|it| it.plan.title == "The square").unwrap().name;
    let remove = json!([{ "action": "remove", "id": "eat" }]);
    let (worked, said) = agent.call("change_plan", json!({ "project": "Town", "plan": square, "changes": remove }));
    assert!(worked && !said.contains("No step checks"), "{said}");
    // A plan that isn't in the round doesn't count, and doesn't have the round's.
    let alone = json!({ "project": "Town", "plan": "# The pier\nBranch: big-build\n\n- Planks\n" });
    let said = agent.call("send_plan", alone).1;
    assert!(said.contains("and no step has them.") && said.contains(&well) && said.contains(&bread), "{said}");
}
