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
