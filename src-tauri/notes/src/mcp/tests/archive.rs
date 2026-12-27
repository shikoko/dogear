//! The plans that an agent replaces with newer ones.

use super::*;

#[test]
fn an_agent_replaces_a_plan_and_hears_what_is_left() {
    let mut agent = Agent::new();
    agent.note("Town", "Too dark", 0.0);
    let send = |plan: &str| agent.call("send_plan", json!({ "project": "Town", "plan": plan }));
    send("# The harbour\nBranch: harbour\n\n- Boats [id: boats]\n- Fish [id: fish]\n- Nets [id: nets]\n");
    send("# Fish\nBranch: fish\n\n- Fish [id: fish]\n");
    agent.store.answer_step("Town", "harbour", "boats", Some((Verdict::Done, "Three")), true).unwrap();
    let change =
        |changes: Value| agent.call("change_plan", json!({ "project": "Town", "plan": "harbour", "changes": changes }));
    let replaced = || change(json!([{ "action": "replaced", "by": ["fish"] }]));
    let (worked, why) = replaced();
    assert!(!worked && why.contains("Read them first, with `read_results`."), "{why}");
    let read = |with: Value| agent.call("read_results", with).1;
    assert!(
        read(json!({ "project": "Town", "plan": "harbour" }))
            .contains("The other plans for Town, newest first: `fish`.")
    );

    let (worked, said) = replaced();
    assert!(worked && said.contains("- It's in the archive, because it's replaced by `fish`."), "{said}");
    assert!(said.contains("no plan that replaces it has them") && said.ends_with(":\n- `nets`"), "{said}");
    // It's still there to read, with the answers, but it isn't the newest.
    let words = read(json!({ "project": "Town", "plan": "harbour" }));
    assert!(words.contains("Three") && words.contains("It's in the archive"), "{words}");
    let words = read(json!({ "project": "Town" }));
    assert!(words.contains("test plan \"Fish\"") && words.ends_with("\nIn the archive: `harbour`."), "{words}");
    // Nobody would see these.
    let (worked, why) = change(json!([{ "action": "remove", "id": "nets" }]));
    assert!(!worked && why.contains("Change what replaced it instead: `fish`."), "{why}");
    let (worked, why) = send("# Nets\nBranch: nets\nReplaced by: fish\n\n- Nets\n");
    assert!(!worked && why.contains("- Line 3: Leave this line out."), "{why}");

    agent.store.put_back("Town", "harbour").unwrap();
    let (worked, said) = replaced();
    assert!(worked && said.contains("the person put it back in their list, so it stays there"), "{said}");
}
