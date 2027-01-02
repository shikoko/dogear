//! The test plans, as an agent uses them.

use super::*;

#[test]
fn a_test_plan_goes_to_the_person_and_its_results_come_back() {
    let mut agent = Agent::new();
    agent.note("Lantern Town", "Too dark", 0.0);
    fs::create_dir(agent.folder.path().join(".live")).unwrap();
    let send = |project: &str, plan: &str| agent.call("send_plan", json!({ "project": project, "plan": plan }));
    let plan = "# Rain\nBranch: feature/rain\n\n## Walk\n- Start the game: `npm run game`\n- Look at the rain\n";

    let (worked, why) = send("Lantern Village", plan);
    assert!(!worked && why.contains("Its projects: Lantern Town."), "{why}");
    let (worked, why) = send("Lantern Town", "# Rain\n\n- Look: `rain\n- Stop:\n");
    assert!(
        !worked && why.contains("isn't saved") && why.contains("- Line 3: ") && why.contains("- Line 4: "),
        "{why}"
    );
    assert!(agent.store.plans().is_empty());
    let (worked, said) = send("lantern town", plan);
    assert!(worked && said.contains("`feature-rain`") && said.contains("2 of 2"), "{said}");

    let store = &agent.store;
    store.answer_step("Lantern Town", "feature-rain", "start the game", Some((Verdict::Done, "")), true).unwrap();
    let wrong = Note { text: "It rains inside".into(), ..Note::default() };
    store.wrong_at("Lantern Town", "feature-rain", "look at the rain", &wrong, Local::now()).unwrap();
    let (worked, read) = agent.call("read_results", json!({ "project": "Lantern Town" }));
    assert!(worked && read.contains("\"It rains inside\"") && read.contains("- Look at the rain\n"), "{read}");
    let made = store.list().into_iter().find(|listed| listed.note.text == "It rains inside").unwrap();
    assert_eq!(made.note.status, Status::Claude);

    let (_, said) = send("Lantern Town", &plan.replace("the rain\n", "the rain [again: only outside now]\n"));
    assert!(said.contains("1 of 2") && agent.store.plans().len() == 1, "{said}");
    let (worked, why) = agent.call("read_results", json!({ "project": "Lantern Town", "plan": "snow" }));
    assert!(!worked && why.contains("`feature-rain`"), "{why}");
}

#[test]
fn single_steps_can_change_and_only_those_come_back() {
    let mut agent = Agent::new();
    let bench = agent.note("Town", "The bench", 0.0);
    let bench = bench.strip_prefix("Town/").unwrap();
    let plan = "# Rain\nBranch: rain\nVersion: 0.4\n\n## Walk\n- The lamps come on [id: lamps]\n- Look up [id: up]\n- Look down\n";
    assert!(agent.call("send_plan", json!({ "project": "Town", "plan": plan })).0);
    agent.store.answer_step("Town", "rain", "lamps", Some((Verdict::Done, "")), true).unwrap();
    let change =
        |changes: Value| agent.call("change_plan", json!({ "project": "town", "plan": "`rain`", "changes": changes }));
    let bench_step = format!("- The bench is gone [id: bench] [note: {bench}]");
    let (worked, said) = change(json!([
        { "action": "replace", "id": "lamps", "step": "- Every lamp comes on\n  See: Light" },
        { "action": "replace", "id": "look down", "step": "- Look at the ground" },
        { "action": "add", "section": "Walk", "step": bench_step },
        { "action": "remove", "id": "up" },
        { "action": "version", "version": "0.5" },
        { "action": "title", "title": "Rain at night" },
        { "action": "text", "text": "It's dark now." },
        { "action": "text", "section": "walk", "text": "Go slowly." },
    ]));
    assert!(
        worked && said.starts_with("`rain` is changed. It has 3 steps now, and 2 of them are left to do.\n\n- "),
        "{said}"
    );
    for words in [
        "- Changed `lamps`. It keeps its answer.\n- Changed `look down`. It's left to do.\n- Added `bench`.\n- Removed `up`.\n",
        "- The version is 0.5 now.\n- The title is \"Rain at night\" now.\n- Changed the text under the title.\n- Changed the text \
         under \"walk\".",
        &format!("what you changed for `{bench}` yet"),
    ] {
        assert!(said.contains(words), "{words}\n\n{said}");
    }
    assert!(!said.contains("Every lamp"), "{said}");
    let fixed = json!({ "note": format!("Town/{bench}"), "fix": "Moved.", "why_no_after": "It's a sound." });
    assert!(agent.ready(&[fixed], "rain").0);
    let (_, said) = change(json!([{ "action": "replace", "id": "bench", "step": "- The bench is away" }]));
    assert!(said.contains(&format!("No step checks `{bench}` any more.")), "{said}");
    let (_, said) = change(json!([{ "action": "replace", "id": "bench", "step": bench_step }]));
    assert!(said.ends_with("- Changed `bench`. It's left to do."), "{said}");
    let (worked, said) =
        change(json!([{ "action": "replace", "id": "lamps", "step": "- The lamps [again: brighter]" }]));
    assert!(worked && said.ends_with("3 of them are left to do.\n\n- Changed `lamps`. It's left to do."), "{said}");
    let (worked, why) = change(json!([{ "action": "remove", "id": "lamps" }, { "action": "remove", "id": "up" }]));
    assert!(
        !worked && why.contains("- Change 2: ") && why.contains("[id: lamps] [id: look down] [id: bench]"),
        "{why}"
    );

    // Its results say what the steps go by, without the plan.
    let results = |with: Value| agent.call("read_results", with).1;
    let short = results(json!({ "project": "Town", "without_text": true }));
    assert!(
        short.contains("- Walk: [id: lamps] [id: look down] [id: bench]\n") && !short.contains("Branch:"),
        "{short}"
    );
    assert!(results(json!({ "project": "Town" })).contains("Branch: rain\nVersion: 0.5\n"));
    let (worked, why) = agent.call("change_plan", json!({ "project": "Town", "plan": "snow", "changes": [] }));
    assert!(!worked && why.contains("There are `rain`"), "{why}");
}

#[test]
fn a_step_never_says_to_press_the_button_beside_it() {
    let mut agent = Agent::new();
    agent.note("Town", "The bench", 0.0);
    let plan = |go: &str| {
        format!("# Rain\nBranch: rain\n\n- Walk [id: walk]\n  Do: {go}\n  There: `go 1 2`\n- Look [id: look]\n")
    };
    let send = |text: &str| agent.call("send_plan", json!({ "project": "Town", "plan": text }));
    let old = plan("Go to the well: press T (Go there)");
    let (worked, why) = send(&old);
    assert!(!worked && why.contains("- Line 5: ") && why.ends_with("like \"Go to the well\"."), "{why}");
    assert!(send(&plan("Go to the well")).0);

    // One from before can have it, and its other steps can change.
    let file = &agent.store.plans()[0].file;
    fs::write(file, &old).unwrap();
    let change = |step: Value| {
        let changes = json!([{ "action": "replace", "id": step["id"], "step": step["step"] }]);
        agent.call("change_plan", json!({ "project": "Town", "plan": "rain", "changes": changes }))
    };
    let (worked, said) = change(json!({ "id": "look", "step": "- Look up" }));
    assert!(worked, "{said}");
    let (worked, why) = change(json!({ "id": "walk", "step": "- Walk\n  Do: Go up (press T)\n  There: `go 1 2`" }));
    assert!(!worked && why.contains("- Change 1, line 2: "), "{why}");
    assert!(fs::read_to_string(file).unwrap().contains("press T (Go there)"));
}

#[test]
fn a_plan_is_told_which_notes_it_leaves_out() {
    let mut agent = Agent::new();
    let [bench, lamp, sky, dog] = ["The bench", "The lamp", "The sky", "The dog"].map(|text| {
        let name = agent.note("Town", text, 0.0);
        name.strip_prefix("Town/").unwrap().to_string()
    });
    let fixed = |id: &str, branch: &str| {
        let with = json!({ "note": format!("Town/{id}"), "fix": "Moved.", "why_no_after": "It's a sound." });
        let (worked, said) = agent.ready(&[with], branch);
        assert!(worked, "{said}");
        said
    };
    assert!(!fixed(&bench, "feature/rain").contains("test plan"));
    fixed(&sky, "feature/snow");
    let plan = format!("# Rain\nBranch: feature/rain\n\n- Run Tools > Town > Walk\n- Look at the dog [note: {dog}]\n");
    let (_, said) = agent.call("send_plan", json!({ "project": "Town", "plan": plan }));
    assert!(
        said.contains(&format!("- `{bench}`: The bench")) && !said.contains(&sky) && !said.contains(&lamp),
        "{said}"
    );
    assert!(
        said.contains(&format!("what you changed for `{dog}` yet")) && said.contains("take \"Run Tools > Town"),
        "{said}"
    );

    let said = fixed(&lamp, "feature/rain");
    assert!(said.contains("`feature-rain`") && said.contains(&format!("`[note: {lamp}]`")), "{said}");
    fixed(&dog, "feature/rain");
    let plan = format!(
        "# Rain\nBranch: feature/rain\n\n- Look around [note: {bench}, {lamp}]\n  Menu: Tools > Town > Walk\n\
         - Look at the dog [note: {dog}]\n"
    );
    let (_, said) = agent.call("send_plan", json!({ "project": "Town", "plan": plan }));
    assert!(said.contains("2 of 2") && said.ends_with("how it went."), "{said}");
}

#[test]
fn an_agent_is_told_which_answers_a_plan_lost_and_how_to_keep_them() {
    let mut agent = Agent::new();
    agent.note("Town", "Too dark", 0.0);
    let send = |steps: &str| {
        let plan = format!("# Rain\nBranch: rain\n\n{steps}\n");
        agent.call("send_plan", json!({ "project": "Town", "plan": plan })).1
    };
    send("- Press [E] at the well\n- The lamps come on [id: lamps]\n- Look\n- Stop here");
    for key in ["press [e] at the well", "lamps", "look"] {
        agent.store.answer_step("Town", "rain", key, Some((Verdict::Done, "")), true).unwrap();
    }
    let said = send("- Talk at the well\n- The lamps go on [id: lamps]\n- Look\n- Stop there");
    assert!(said.contains("2 of 4") && said.ends_with("\n- [id: press [e] at the well]"), "{said}");
    let said = send("- Talk at the well [id: press [e] at the well]\n- The lamps go on [id: lamps]\n- Look");
    assert!(said.contains("0 of 3") && !said.contains("[id:"), "{said}");
}

#[test]
fn an_agent_can_read_what_was_said_before_a_plan_changed() {
    let mut agent = Agent::new();
    agent.note("Town", "Too dark", 0.0);
    let plan = "# Rain\nBranch: rain\nVersion: 0.4\n\n- Is it too heavy? [id: heavy]\n- Look up [id: up]\n";
    let send = |plan: &str| agent.call("send_plan", json!({ "project": "Town", "plan": plan })).1;
    let read = |earlier: Option<u32>| agent.call("read_results", json!({ "project": "Town", "earlier": earlier }));
    send(plan);
    let (worked, why) = read(Some(1));
    assert!(!worked && why.contains("Nothing is kept of an earlier time for `rain`"), "{why}");
    assert!(!read(None).1.contains("earlier"));
    agent.store.answer_step("Town", "rain", "heavy", Some((Verdict::Done, "A bit")), true).unwrap();

    let said = send(&plan.replace("0.4", "0.5").replace("- Is it too heavy? [id: heavy]\n", ""));
    assert!(said.contains("`read_results` still gives what they said, with `earlier`"), "{said}");
    let now = read(None).1;
    assert!(now.contains("gives what they said then:\n- 1: \"Rain\" for 0.4, until 20"), "{now}");
    let (worked, then) = read(Some(1));
    assert!(worked && then.contains("- Is it too heavy? [id: heavy]\n  My answer: A bit\n"), "{then}");
    let (worked, why) = read(Some(2));
    assert!(!worked && why.contains("no earlier time 2 for `rain`") && why.contains("- 1: \"Rain\""), "{why}");
}

#[test]
fn an_agent_is_told_how_to_write_what_is_only_for_some_cases() {
    let mut agent = Agent::new();
    agent.note("Town", "Too dark", 0.0);
    let send = |steps: &str| {
        let plan = format!("# Rain\nBranch: rain\n\n{steps}\n");
        agent.call("send_plan", json!({ "project": "Town", "plan": plan }))
    };
    let (worked, why) = send("- Build\n- Only if it can't go on: build by hand");
    assert!(!worked && why.contains("- Line 5: This step is only for some cases. Put `Ask:`"), "{why}");
    let (worked, said) = send("- Build\n- Count the lamps. If it isn't 12, tell me");
    assert!(worked && said.contains("\"Count the lamps. If it isn't 12, tell me\" has an if in it."), "{said}");
    let plan = "- Build\n  Ask: Did it end well?\n- If yes: Look\n- If no: Build by hand\n- If no: Look twice\n- Commit it\n  \
                Commit: new rain/build";
    let (worked, said) = send(plan);
    assert!(worked && said.contains("left to do: 2 of 2. 3 more depend on what they answer."), "{said}");
    agent.store.answer_step("Town", "rain", "build", Some((Verdict::Done, "No")), true).unwrap();
    let read = agent.call("read_results", json!({ "project": "Town" })).1;
    let steps = "- Done: Build\n  Did it end well? No.\n- Not yet: Build by hand\n- Not yet: Look twice\n- Not yet: Commit it\n";
    assert!(read.contains(steps), "{read}");
}

#[test]
fn a_note_that_another_part_has_isnt_missing() {
    let mut agent = Agent::new();
    let [bench, lamp] = ["The bench", "The lamp"].map(|text| agent.note("Town", text, 0.0));
    let send = |part: u32, steps: &str| {
        let plan = format!("# Rain, part {part} of 2\nBranch: rain\n\n{steps}\n");
        agent.call("send_plan", json!({ "project": "Town", "plan": plan }))
    };
    let is_gone = format!("- The bench is gone [note: {}]", bench.strip_prefix("Town/").unwrap());
    assert!(send(1, &is_gone).0 && send(2, "- Look up").0);
    assert_eq!(agent.store.plans().len(), 2);
    let fixed = |note: &str| json!({ "note": note, "fix": "Moved.", "why_no_after": "It's a sound." });
    let (worked, said) = agent.ready(&[fixed(&bench), fixed(&lamp)], "rain");
    assert!(worked && said.contains("the-lamp]`") && !said.contains("the-bench]`"), "{said}");
}

#[test]
fn an_agent_can_say_that_a_plan_isnt_ready_and_later_that_it_is() {
    let mut agent = Agent::new();
    agent.note("Town", "Too dark", 0.0);
    let plan = "# Rain\nBranch: rain\nNot ready: a fix is being merged\n\n- Look up [id: up]\n- Look down [id: down]\n";
    let send = |plan: &str| agent.call("send_plan", json!({ "project": "Town", "plan": plan })).1;
    let change =
        |change: Value| agent.call("change_plan", json!({ "project": "Town", "plan": "rain", "changes": [change] }));
    let results = || agent.call("read_results", json!({ "project": "Town", "without_text": true })).1;
    let hidden =
        "The person doesn't see the steps yet, only that the plan isn't ready, and why: \"a fix is being merged\".";
    let said = send(plan);
    assert!(said.contains(hidden) && results().contains(&format!("\n\n{hidden}")), "{said}");

    let (worked, said) = change(json!({ "action": "ready" }));
    assert!(worked && said.ends_with("\n- It's ready to test, and the person sees its steps."), "{said}");
    assert!(!results().contains("isn't ready"));
    let (worked, said) = change(json!({ "action": "not_ready", "reason": "the build is running" }));
    assert!(
        worked && said.contains("\n- It's marked as not ready: the build is running\n\nThe person doesn't"),
        "{said}"
    );
    let (worked, why) = change(json!({ "action": "not_ready" }));
    assert!(!worked && why.contains("Change 1: Say why the plan isn't ready"), "{why}");
    let said = send(&plan.replace("Not ready: a fix is being merged\n", ""));
    assert!(said.contains("It was marked as not ready. This one has no `Not ready:` line"), "{said}");
}

#[test]
fn a_question_about_one_step_gets_only_that_step_and_changes_nothing() {
    let mut agent = Agent::new();
    let [bench, well] = ["The bench", "The well"].map(|text| {
        let name = agent.note("Town", text, 0.0);
        name.strip_prefix("Town/").unwrap().to_string()
    });
    let plan = format!(
        "# Rain\nBranch: rain\nVersion: 0.4\n\n## Walk\n- The lamps come on [id: lamps]\n  Do: Wait for the evening\n  \
         See: Light\n- Look up\n- Look around [id: around] [note: {bench}, {well}]\n"
    );
    assert!(agent.call("send_plan", json!({ "project": "Town", "plan": plan })).0);
    let store = &agent.store;
    store.answer_step("Town", "rain", "look up", Some((Verdict::Done, "")), true).unwrap();
    let made =
        |text: &str, step: &str| Note { text: text.into(), step: step.into(), plan: "rain".into(), ..Note::default() };
    store.wrong_at("Town", "rain", "lamps", &made("They stay dark", "lamps"), Local::now()).unwrap();
    store.create("Town", &made("The dog is gone", "lamps"), Local::now()).unwrap();
    store.create("Town", &made("The sky is red", "look up"), Local::now()).unwrap();
    let before = store.list();

    let ask = |step: &str| agent.call("read_results", json!({ "project": "Town", "plan": "rain", "step": step }));
    let (worked, said) = ask("lamps");
    assert!(
        worked
            && said.starts_with(
                "This step is in the test plan \"Rain\" (`rain`) for 0.4, under \"Walk\":\n\n- The lamps come on [id: lamps]\n  \
                 Do: Wait for the evening\n  See: Light\n\nHow it went, in the person's words:\n\n- Wrong: The lamps come on\n  \
                 \"They stay dark\"\n"
            )
            && said.contains("don't say that it's wrong:\n- \"The dog is gone\", made at \"The lamps come on\"\n"),
        "{said}"
    );
    assert!(!said.contains("Look up") && !said.contains("The sky"), "{said}");
    assert!(ask("Look Up").1.contains("\n- Done: Look up\n"));
    // One that checks several notes, by what the app copies.
    for name in ["around", &format!("around [{bench}]")] {
        let (_, said) = ask(name);
        assert!(said.contains(&format!("- Not yet: Look around [note: {bench}]\n- Not yet: Look around")), "{said}");
    }
    let (worked, why) = ask("the moon");
    assert!(!worked && why.contains("- Walk: [id: lamps] [id: look up] [id: around]"), "{why}");

    // You didn't give it the results, so nothing is the agent's.
    let statuses = |all: &[crate::store::Listed]| all.iter().map(|it| it.note.status).collect::<Vec<_>>();
    assert_eq!(statuses(&agent.store.list()), statuses(&before));
    assert!(agent.store.plans()[0].answers.values().all(|answer| !answer.told));
}
