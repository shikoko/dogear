//! A test run, as an agent reads it: the person starts it, and Dogear does the steps.

use super::waits::{how, wait_with};
use super::*;
use crate::printed::Line;
use crate::test_run::{Cut, RanCommand, RanStep, Starts};

const PLAN: &str = "# Rain
Branch: rain

## The bakery
- Buy a loaf [id: loaf]
  There: `go baker`
  Check: `bag count bread`: 1
- Look up [id: up]
## Outside
- Make it rain [id: rain]
  Do: `weather rain`
";

fn with_a_plan() -> Agent {
    let agent = Agent::new();
    agent.store.add_plan("Town", PLAN, Local::now()).unwrap();
    agent
}

fn begin(agent: &Agent) -> std::path::PathBuf {
    agent
        .store
        .begin_test_run("Town", "rain", Starts { version: "0.4.1".into(), ..Starts::default() }, Local::now())
        .unwrap()
}

/// The first step went wrong, and the app closed at the second.
fn run(agent: &Agent) {
    let folder = begin(agent);
    let jpeg = {
        let mut jpeg = std::io::Cursor::new(Vec::new());
        image::RgbImage::from_pixel(64, 36, image::Rgb([9, 90, 200]))
            .write_to(&mut jpeg, image::ImageFormat::Jpeg)
            .unwrap();
        jpeg.into_inner()
    };
    for name in ["a-1.jpg", "a-2.jpg", "a.jpg", "a.mp4"] {
        fs::write(folder.join(name), &jpeg).unwrap();
    }
    let place = RanCommand { command: "go baker".into(), place: true, ..RanCommand::default() };
    let check = RanCommand {
        command: "bag count bread".into(),
        should: "1".into(),
        said: "0".into(),
        right: Some(false),
        ..RanCommand::default()
    };
    let ran = RanStep {
        step: "loaf".into(),
        film: "a.mp4".into(),
        seconds: 14.2,
        picture: "a.jpg".into(),
        moments: vec!["a-1.jpg".into(), "a-2.jpg".into()],
        commands: vec![place, check],
        printed: "a.txt".into(),
        lines: 12,
        wrong: 2,
        errors: vec![Line { number: 3, text: "Error: no bread".into(), error: true }],
        ..RanStep::default()
    };
    agent.store.keep_ran("Town", "rain", ran).unwrap();
    agent.store.run_goes_to("Town", "rain", "rain").unwrap();
    let refused = RanCommand {
        command: "weather rain".into(),
        refused: "Town couldn't run it: You're inside.".into(),
        ..RanCommand::default()
    };
    let unfilmed = "The clip couldn't be made: nothing was recorded".to_string();
    let ran = RanStep { step: "rain".into(), commands: vec![refused], unfilmed, ..RanStep::default() };
    agent.store.keep_ran("Town", "rain", ran).unwrap();
}

#[test]
fn an_agent_reads_what_happened_and_sees_moments_of_a_film() {
    let agent = with_a_plan();
    let (worked, why) = agent.call("read_run", json!({ "project": "Town" }));
    assert!(!worked && why.contains("Only the person can start one"), "{why}");
    run(&agent);
    let (_, going) = agent.call("read_run", json!({ "project": "Town", "plan": "rain" }));
    assert!(going.contains("still going on, and is at \"Make it rain\""), "{going}");
    agent.store.end_test_run("Town", "rain", Some(Cut::Closed), Local::now()).unwrap();
    let (worked, said) = agent.call("read_run", json!({ "project": "Town" }));
    for part in [
        "in version 0.4.1",
        "It did 2 steps. At 2 of them",
        "The app closed at \"Make it rain\".",
        "1. \"Buy a loaf\" (in \"The bakery\")\n   - Went to `go baker`.",
        "Checked `bag count bread`: it said 0, and it should say 1. That's wrong.",
        "wrote 12 lines in its log. 2 say error: ",
        "line 3: Error: no bread\n     and 1 more",
        "Film, 14 s: ",
        "2. \"Make it rain\" (in \"Outside\")\n   - Gave it `weather rain`, and that didn't work: Town couldn't run it",
        "There's no film. The clip couldn't be made",
        "can't do them by itself:\n- \"Look up\"",
        "for the person to say",
    ] {
        assert!(worked && said.contains(part), "{part}\n\n{said}");
    }
    let (_, results) = agent.call("read_results", json!({ "project": "Town" }));
    assert!(results.contains("filmed them. It did 2 steps.") && results.contains("`read_run`"), "{results}");
    let film = said.lines().find_map(|line| line.trim().strip_prefix("- Film, 14 s: ")).unwrap();
    assert!(Path::new(film).is_file(), "{film}");

    let answer = agent.say(&[json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
        "name": "read_run", "arguments": { "project": "Town", "step": 1 }, "_meta": {
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientCapabilities": {},
            "io.modelcontextprotocol/clientInfo": { "name": "claude-code", "version": "2" } } } })]);
    let content = answer[0]["result"]["content"].as_array().unwrap();
    let kinds: Vec<_> = content.iter().map(|it| it["type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["text", "text", "image", "text", "image"]);
    let (worked, why) = agent.call("read_run", json!({ "project": "Town", "step": 3 }));
    assert!(!worked && why.contains("no step 3"), "{why}");
}

#[test]
fn its_files_are_shown_by_their_paths() {
    let agent = with_a_plan();
    run(&agent);
    let folder = agent.folder.path().join("Town").join("plans").join("rain.run");
    let see = |with: Value| agent.call("see_pictures", with);
    assert_eq!(see(json!({ "note": folder.join("a-2.jpg") })), (true, "a-2.jpg:".into()));
    assert_eq!(see(json!({ "note": folder })), (true, "a.jpg:".into()));
    let (worked, why) = see(json!({ "note": folder.join("a.mp4") }));
    assert!(!worked && why.contains("isn't a picture"), "{why}");
    let (worked, why) = see(json!({ "note": folder, "pictures": ["run.json"] }));
    assert!(!worked && why.contains("no file called"), "{why}");
}

#[test]
fn a_wait_ends_once_the_run_has() {
    let agent = with_a_plan();
    let wait = || wait_with(&agent, json!({ "project": "Town", "plans": ["rain"] }));
    let one = wait();
    run(&agent);
    assert_eq!(how(&agent, &one)["status"], json!("working"));
    agent.store.end_test_run("Town", "rain", None, Local::now()).unwrap();
    let over = how(&agent, &one)["result"]["content"][0]["text"].as_str().unwrap().to_string();
    assert!(over.contains("has ended. It did 2 steps. At 2") && over.contains("`read_run`"), "{over}");
    // It's told once, and not at all if it has read it already.
    let two = wait();
    assert_eq!(how(&agent, &two)["status"], json!("working"));
    begin(&agent);
    agent.store.end_test_run("Town", "rain", Some(Cut::Stopped), Local::now()).unwrap();
    agent.call("read_run", json!({ "project": "Town" }));
    assert_eq!(how(&agent, &two)["status"], json!("working"));
}
