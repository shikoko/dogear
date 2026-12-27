//! The steps that an agent moves to other plans.

use super::*;

#[test]
fn an_agent_splits_a_plan_that_was_started() {
    let mut agent = Agent::new();
    agent.note("Town", "Too dark", 0.0);
    let send = |plan: &str| agent.call("send_plan", json!({ "project": "Town", "plan": plan }));
    send(
        "# The build\nBranch: build\n\n## Sea\n- Boats [id: boats]\n- Fish [id: fish]\n\n## Town\n- Lamps [id: lamps]\n",
    );
    send("# The sea at night\nBranch: sea\n\n- Waves [id: waves]\n");
    send("# The lamps\nBranch: lamps\n\n- Lamps [id: lamps]\n");
    agent.store.answer_step("Town", "build", "boats", Some((Verdict::Done, "Three")), true).unwrap();
    let change =
        |changes: Value| agent.call("change_plan", json!({ "project": "Town", "plan": "build", "changes": changes }));
    let (worked, said) = change(json!([
        { "action": "move", "id": "boats", "to": "sea", "section": "Steps" },
        { "action": "move", "id": "lamps", "to": "lamps" },
    ]));
    assert!(worked, "{said}");
    let words = "`build` is changed. It has 1 steps now, and 1 of them are left to do.\n\n\
                 - Moved `boats` to `sea`. It keeps its answer.\n\
                 - Moved `lamps` to `lamps`. It had no answer yet.\n\n\
                 `sea` has 2 steps now, and 1 of them are left to do.\n\n\
                 `lamps` has 1 steps now, and 1 of them are left to do.";
    assert_eq!(said, words);
    let read = |plan: &str| agent.call("read_results", json!({ "project": "Town", "plan": plan })).1;
    assert!(read("sea").contains("Three") && !read("build").contains("Three"));

    let (worked, said) = change(json!([{ "action": "move", "id": "fish", "to": "sea" }]));
    assert!(
        worked && said.contains("No step is left in `build`. It's in the archive, because it's replaced by `sea`."),
        "{said}"
    );
    assert!(read("build").contains("It's in the archive"));
    // It has no steps left, and still nobody finished it.
    let wait = agent.call("wait_for_person", json!({ "project": "Town", "plans": ["build"] })).1;
    assert!(wait.contains("newer plans replace that one"), "{wait}");
    let (worked, why) = change(json!([{ "action": "move", "id": "whales", "to": "sea" }]));
    assert!(!worked && why.contains("The plan has no step that goes by \"whales\"."), "{why}");
}
