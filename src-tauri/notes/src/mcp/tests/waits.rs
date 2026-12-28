//! An AI that waits, as its program does it for it.

use super::*;
use crate::runs::{Run, State};

const PLAN: &str = "# Rain\nBranch: rain\n- Build\n  Run: npm run build\n- Stop: Tell me\n- Look up\n";

/// What a program that can wait says with every message.
fn meta(can_wait: bool) -> Value {
    let extensions = if can_wait { json!({ "io.modelcontextprotocol/tasks": {} }) } else { json!({}) };
    json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": { "extensions": extensions },
        "io.modelcontextprotocol/clientInfo": { "name": "claude-code", "version": "2" }
    })
}

/// Each time a new server, as if the AI's program had been closed meanwhile.
fn ask(agent: &Agent, method: &str, mut with: Value) -> Value {
    with["_meta"] = meta(true);
    agent.say(&[json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": with })]).remove(0)
}

fn wait(agent: &Agent, plans: Value) -> Value {
    wait_with(agent, json!({ "project": "Town", "plans": plans }))
}

pub(super) fn wait_with(agent: &Agent, asked: Value) -> Value {
    ask(agent, "tools/call", json!({ "name": "wait_for_person", "arguments": asked }))["result"].clone()
}

pub(super) fn how(agent: &Agent, wait: &Value) -> Value {
    ask(agent, "tasks/get", json!({ "taskId": wait["taskId"] }))["result"].clone()
}

fn with_a_plan() -> Agent {
    let agent = Agent::new();
    agent.store.add_plan("Town", PLAN, Local::now()).unwrap();
    agent
}

fn done(agent: &Agent, key: &str) {
    agent.store.answer_step("Town", "rain", key, Some((Verdict::Done, "")), true).unwrap();
}

#[test]
fn a_wait_ends_with_what_the_ai_has_to_know() {
    let agent = with_a_plan();
    let one = wait(&agent, json!(["`rain`"]));
    assert_eq!(
        (&one["resultType"], &one["status"], &one["pollIntervalMs"]),
        (&json!("task"), &json!("working"), &json!(5000))
    );
    assert_eq!(how(&agent, &one)["status"], json!("working"));

    let run = Run { step: "build".into(), command: "npm run build".into(), ..Run::default() };
    let (run, mut file) = agent.store.start_run("Town", "rain", run).unwrap();
    std::io::Write::write_all(&mut file, b"error: no lamps\n").unwrap();
    assert_eq!(how(&agent, &one)["status"], json!("working"));
    agent.store.end_run("Town", "rain", &Run { state: State::Failed, lines: 1, ..run }).unwrap();
    let over = how(&agent, &one);
    let words = over["result"]["content"][0]["text"].as_str().unwrap();
    for part in
        ["In `rain` (\"Rain\"), a test plan for Town:", "failed at \"Build\"", "error: no lamps", "`read_results`"]
    {
        assert!(words.contains(part), "{part}\n\n{words}");
    }
    // It says the same however often it's asked.
    assert_eq!((&over["status"], &over), (&json!("completed"), &how(&agent, &one)));

    // The next wait is only for what's new.
    let two = wait(&agent, json!([]));
    assert_eq!(how(&agent, &two)["status"], json!("working"));
    done(&agent, "build");
    let words = how(&agent, &two)["result"]["content"][0]["text"].as_str().unwrap().to_string();
    assert!(words.contains("They're at a stop: \"Tell me\"") && !words.contains("failed"), "{words}");
}

#[test]
fn what_happened_before_the_wait_is_said_right_away() {
    let agent = with_a_plan();
    done(&agent, "build");
    let now = wait(&agent, json!([]));
    assert!(now["content"][0]["text"].as_str().unwrap().contains("They're at a stop"), "{now}");
    assert_eq!(wait(&agent, json!([]))["status"], json!("working"));
    done(&agent, "tell me");
    done(&agent, "look up");
    assert!(wait(&agent, json!([]))["content"][0]["text"].as_str().unwrap().contains("They've finished"));
    assert!(wait(&agent, json!([]))["content"][0]["text"].as_str().unwrap().contains("nothing to wait for"));
}

#[test]
fn what_the_ai_read_itself_doesnt_end_its_wait() {
    let agent = with_a_plan();
    let one = wait(&agent, json!([]));
    done(&agent, "build");
    assert!(agent.call("read_results", json!({ "project": "Town" })).1.contains("I've stopped at"));
    assert_eq!(how(&agent, &one)["status"], json!("working"));
    done(&agent, "tell me");
    done(&agent, "look up");
    assert_eq!(how(&agent, &one)["status"], json!("completed"));
}

#[test]
fn one_wait_has_several_plans_and_ends_if_they_are_gone() {
    let agent = with_a_plan();
    let second = "# Snow\nBranch: snow\n- Look at the snow\n";
    agent.store.add_plan("Town", second, Local::now()).unwrap();
    let both = wait(&agent, json!(["rain", "snow"]));
    agent.store.answer_step("Town", "snow", "look at the snow", Some((Verdict::Done, "")), true).unwrap();
    let over = how(&agent, &both).to_string();
    assert!(over.contains("In `snow`") && !over.contains("In `rain`"), "{over}");

    let left = wait(&agent, json!(["rain"]));
    fs::remove_file(agent.folder.path().join("Town/plans/rain.md")).unwrap();
    assert!(how(&agent, &left).to_string().contains("isn't in Dogear now"));
    let wrong = wait(&agent, json!(["hail"]));
    assert!(wrong["isError"] == json!(true) && wrong.to_string().contains("`snow`"), "{wrong}");
}

#[test]
fn a_wait_can_be_given_up_and_one_that_never_was_is_an_error() {
    let agent = with_a_plan();
    let one = wait(&agent, json!([]));
    let gone = ask(&agent, "tasks/cancel", json!({ "taskId": one["taskId"] }));
    assert!(gone["error"].is_null(), "{gone}");
    done(&agent, "build");
    assert_eq!(how(&agent, &one)["status"], json!("cancelled"));
    let never = ask(&agent, "tasks/get", json!({ "taskId": "wait-0" }));
    assert!(never["error"]["message"].as_str().unwrap().contains("no such wait"), "{never}");
}

#[test]
fn an_ai_whose_program_cant_wait_is_told_so() {
    let agent = with_a_plan();
    let (worked, said) = agent.call("wait_for_person", json!({ "project": "Town" }));
    assert!(worked && said.contains("can't wait for this"), "{said}");
    done(&agent, "build");
    assert!(agent.call("wait_for_person", json!({ "project": "Town" })).1.contains("They're at a stop"));
}

#[test]
fn nobody_waits_for_a_plan_in_the_archive() {
    let agent = with_a_plan();
    agent.store.add_plan("Town", "# Fish\nBranch: fish\n\n- Fish\n", Local::now()).unwrap();
    let one = wait(&agent, json!(["rain"]));
    let changes = json!([{ "action": "replaced", "by": ["fish"] }]);
    let (worked, said) = agent.call("change_plan", json!({ "project": "Town", "plan": "rain", "changes": changes }));
    assert!(worked, "{said}");
    let words = json!("There's nothing to wait for: newer plans replace that one. Wait for those.");
    assert_eq!(how(&agent, &one)["result"]["content"][0]["text"], words);
    assert_eq!(wait(&agent, json!(["rain"]))["content"][0]["text"], words);
    assert_eq!(wait(&agent, json!([]))["resultType"], json!("task"));
}
