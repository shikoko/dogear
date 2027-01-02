//! The cloud copy's tools, one message at a time, and Dogear doing the same afterwards.

use std::fs;

use chrono::Local;
use serde_json::json;

use super::*;
use crate::note::{Note, Status};
use crate::plan_answers::Verdict;
use crate::plan_change::Change;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n...";

/// The same note on the person's computer and in the cloud copy.
struct Both {
    folder: tempfile::TempDir,
    pc: Store,
    there: Store,
    id: String,
}

impl Both {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let (pc, there) = (Store::new(folder.path().join("pc")), Store::new(folder.path().join("cloud/notes")));
        let note = Note { text: "The door is stuck".into(), picture: "picture.png".into(), ..Note::default() };
        let made = pc.create("Town", &note, Local::now()).unwrap();
        let copy = there.root().join("Town").join(&made.id);
        fs::create_dir_all(&copy).unwrap();
        fs::copy(made.folder.join("note.json"), copy.join("note.json")).unwrap();
        Self { folder, pc, there, id: made.id }
    }

    fn ask(&self, method: &str, with: &Value) -> Reply {
        let picture = |name: &str| format!("Town/{}/{name}", self.id);
        let files = BTreeMap::from([(picture("picture.png"), 14_000_000), (picture("picture.png.small.jpg"), 200_000)]);
        let message = json!({ "jsonrpc": "2.0", "id": 7, "method": method, "params": with });
        let coming = BTreeMap::from([
            ("fresh-1.png".to_string(), (Utc::now() + TimeDelta::minutes(5)).timestamp_millis()),
            ("fresh-2.png".to_string(), 1_798_172_760_000),
        ]);
        let question = Question { message, code: "c0de".into(), fresh: "fresh".into(), files, coming };
        answer(self.there.root().to_path_buf(), question).unwrap()
    }

    /// Whether it worked, what it said, and all of the reply.
    fn call(&self, tool: &str, with: &Value) -> (bool, String, Reply) {
        let reply = self.ask("tools/call", &json!({ "name": tool, "arguments": with }));
        let result = &reply.answer.as_ref().unwrap()["result"];
        let text = result["content"][0]["text"].as_str().unwrap_or_default().to_string();
        (result["isError"] != json!(true) && !result.is_null(), text, reply)
    }

    fn catch_up(&self, reply: &Reply) {
        for done in &reply.done {
            self.pc.catch_up(done, &self.folder.path().join("cloud/sent")).unwrap();
        }
    }
}

#[test]
fn an_agent_starts_there_as_anywhere_and_is_told_what_is_different() {
    let both = Both::new();
    let start =
        json!({ "protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": { "name": "a", "version": "1" } });
    let told = both.ask("initialize", &start).answer.unwrap()["result"]["instructions"].to_string();
    assert!(
        told.contains("copy of them in the cloud") && told.contains("`get_files`") && !told.contains("folder it names")
    );
    let answer = both.ask("tools/list", &json!({})).answer.unwrap();
    let tools = answer["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 27);
    assert!(!answer.to_string().contains("full path"), "{answer:#}");
    // Something that isn't a question has no answer.
    let message = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
    let question =
        Question { message, code: "a".into(), fresh: "b".into(), files: BTreeMap::new(), coming: BTreeMap::new() };
    assert!(super::answer(both.there.root().to_path_buf(), question).unwrap().answer.is_none());
}

#[test]
fn a_note_is_read_there_and_then_its_with_claude_here_too() {
    let both = Both::new();
    let (worked, page, reply) = both.call("read_note", &json!({ "note": both.id }));
    assert!(worked && page.contains("Files for `get_files`: picture.png (13.4 MB)"), "{page}");
    assert!(!page.contains("Folder:") && !page.contains("small.jpg") && page.contains("> The door is stuck"));
    assert_eq!(reply.done.len(), 1);
    both.catch_up(&reply);
    assert_eq!(both.pc.one("Town", &both.id).unwrap().note.status, Status::Claude);
    // Reading it again is nothing new.
    assert!(both.call("read_note", &json!({ "note": both.id })).2.done.is_empty());
}

#[test]
fn pictures_and_files_have_a_stand_in() {
    let both = Both::new();
    let (_, _, reply) = both.call("see_pictures", &json!({ "note": both.id }));
    let shown = &reply.answer.unwrap()["result"]["content"][1];
    assert_eq!((shown["data"].as_str(), shown["mimeType"].as_str()), (Some("c0de-0-"), Some("image/jpeg")));
    let small = format!("Town/{}/picture.png.small.jpg", both.id);
    assert_eq!(reply.wanted, [Wanted::Picture { path: small }]);
    let (_, words, reply) = both.call("get_files", &json!({ "note": both.id }));
    assert!(words.ends_with("- `picture.png` (13.4 MB): c0de-0-"), "{words}");
    assert_eq!(reply.wanted, [Wanted::Link { path: format!("Town/{}/picture.png", both.id) }]);
    for name in ["clip.mp4", "../picture.png", "note.json", "picture.png.small.jpg"] {
        let (worked, words, _) = both.call("get_files", &json!({ "note": both.id, "files": [name] }));
        assert!(!worked && words.contains("There's no file"), "{words}");
    }
}

#[test]
fn a_fix_is_sent_with_its_picture_and_dogear_has_it_too() {
    let both = Both::new();
    both.catch_up(&both.call("read_note", &json!({ "note": both.id })).2);
    let (_, words, reply) = both.call("send_files", &json!({ "files": [{ "name": "My (door).PNG", "size": 11 }] }));
    assert!(words.contains("My (door).PNG as `fresh-0-my-door.png`") && words.contains("\"c0de-0-\""), "{words}");
    let day = (Utc::now() + TimeDelta::hours(24)).format("The files stay here until %Y-%m-%d ").to_string();
    assert!(words.contains(&day), "{words}");
    assert_eq!(reply.wanted, [Wanted::Room { name: "fresh-0-my-door.png".into(), size: 11 }]);
    for file in [json!({ "name": "a.exe", "size": 9 }), json!({ "name": "a.mp4", "size": 60_000_000 })] {
        assert!(!both.call("send_files", &json!({ "files": [file] })).0);
    }
    let fixed = json!({ "notes": [{ "note": both.id, "fix": "Moved the bench", "after_picture": "fresh-0.png" }] });
    let (worked, words, _) = both.call("ready_to_check", &fixed);
    assert!(!worked && words.contains("`send_files`"), "{words}");
    let sent = both.folder.path().join("cloud/sent");
    fs::create_dir_all(&sent).unwrap();
    fs::write(sent.join("fresh-0.png"), PNG).unwrap();
    let (worked, words, reply) = both.call("ready_to_check", &fixed);
    assert!(worked, "{words}");
    let Done::Ready { answer, .. } = &reply.done[0] else { panic!("{:?}", reply.done) };
    assert_eq!(answer.picture, "fresh-0.png");
    both.catch_up(&reply);
    let listed = both.pc.one("Town", &both.id).unwrap();
    assert_eq!((listed.note.status, listed.note.fix.as_str()), (Status::Check, "Moved the bench"));
    assert_eq!(fs::read(listed.folder.join("fix.png")).unwrap(), PNG);
}

#[test]
fn each_reason_a_file_isnt_there_has_its_own_words() {
    let both = Both::new();
    let sent = both.folder.path().join("cloud/sent");
    fs::create_dir_all(&sent).unwrap();
    fs::write(sent.join("fresh-3.mp4"), crate::after::tests::mp4(b"hvc1", 100)).unwrap();
    for (name, why) in [
        ("fresh-1.png", "\"fresh-1.png\" hasn't come yet. Send it with its link, which works until "),
        ("fresh-2.png", "\"fresh-2.png\" never came, and its link stopped working at 04:26 UTC."),
        ("fresh-9.png", "There's no file called \"fresh-9.png\" here."),
        ("../notes/settings.json", "There's no file called"),
    ] {
        let fixed = json!({ "notes": [{ "note": both.id, "fix": "Moved the bench", "after_picture": name }] });
        let (worked, words, reply) = both.call("ready_to_check", &fixed);
        assert!(!worked && words.starts_with(why) && reply.done.is_empty(), "{words}");
    }
    let fixed = json!({ "notes": [{ "note": both.id, "fix": "Moved the bench", "after_video": "`fresh-3.mp4`" }] });
    let (_, words, _) = both.call("ready_to_check", &fixed);
    assert!(words.starts_with("Dogear can't play \"fresh-3.mp4\": its video isn't H.264"), "{words}");
}

#[test]
fn what_a_file_is_called_fits_in_its_name() {
    for (name, called) in [
        ("The Well.mp4", "-the-well"),
        ("../a/b.png", "-b"),
        ("Брунар.png", ""),
        (".png", "-png"),
        (&format!("{} b.png", "a".repeat(39)), &format!("-{}", "a".repeat(39))),
    ] {
        assert_eq!(short(name), called, "{name}");
    }
}

#[test]
fn a_plan_sent_there_is_here_and_its_answers_are_known() {
    let both = Both::new();
    let plan = json!({ "project": "town", "plan": "# Rain\n\n- Look up\n- Look down\n" });
    let (worked, words, reply) = both.call("send_plan", &plan);
    assert!(worked, "{words}");
    both.catch_up(&reply);
    let (here, there) = (both.pc.plans().remove(0), both.there.plans().remove(0));
    assert_eq!(here.name, there.name);
    let key = here.plan.steps().next().unwrap().key.clone();
    for store in [&both.pc, &both.there] {
        store.answer_step("Town", &here.name, &key, Some((Verdict::Done, "")), true).unwrap();
    }
    let (worked, words, reply) = both.call("read_results", &json!({ "project": "Town" }));
    assert!(worked && words.contains("Done: Look up"), "{words}");
    both.catch_up(&reply);
    assert!(both.pc.plan("Town", &here.name).unwrap().answers[&key].told);
    // The new note is with the agent now, as it says when it reads the results.
    assert_eq!(both.pc.one("Town", &both.id).unwrap().note.status, both.there.list()[0].note.status);
}

#[test]
fn what_was_noted_on_the_way_is_in_the_results_after_the_agent_read_it() {
    let both = Both::new();
    both.catch_up(&both.call("send_plan", &json!({ "project": "Town", "plan": "# Rain\n\n- Look up" })).2);
    let name = both.there.plans().remove(0).name;
    both.there.change("Town", &both.id, |note| note.plan.clone_from(&name)).unwrap();
    let noted = "Also noted on the way, separate from the steps:\n- \"The door is stuck\", not about a step";
    let results = || both.call("read_results", &json!({ "project": "Town" })).1;
    both.call("read_note", &json!({ "note": both.id }));
    assert!(results().contains(&format!("{noted} (I told you before)\n")), "{}", results());
    // It isn't there once it's fixed.
    both.there.change("Town", &both.id, |note| note.status = Status::Check).unwrap();
    assert!(!results().contains("The door is stuck"), "{}", results());
}

#[test]
fn steps_changed_there_change_in_the_plan_thats_here() {
    let both = Both::new();
    let plan = json!({ "project": "town", "plan": "# Rain\n\n- Look up [id: up]\n- Look down [id: down]\n" });
    both.catch_up(&both.call("send_plan", &plan).2);
    let name = both.pc.plans().remove(0).name;
    both.pc.answer_step("Town", &name, "up", Some((Verdict::Done, "")), true).unwrap();
    // Another agent changed it here meanwhile.
    let own = json!([{ "action": "remove", "id": "down" }]);
    let own: Vec<Change> = serde_json::from_value(own).unwrap();
    both.pc.change_plan("Town", &name, &own, true).unwrap();
    let change = |changes: Value| {
        let (worked, words, reply) =
            both.call("change_plan", &json!({ "project": "Town", "plan": name, "changes": changes }));
        assert!(worked, "{words}");
        // As it's kept in between.
        let done: Done = serde_json::from_str(&serde_json::to_string(&reply.done[0]).unwrap()).unwrap();
        both.pc.catch_up(&done, both.folder.path()).unwrap();
    };
    let steps = |store: &Store| {
        let plan = store.plan("Town", &name).unwrap();
        plan.plan.steps().map(|step| (step.key.clone(), step.text.clone())).collect::<Vec<_>>()
    };
    let there = |key: &str, text: &str| (key.to_string(), text.to_string());
    change(json!([
        { "action": "replace", "id": "up", "step": "- Look at the sky" },
        { "action": "add", "after": "up", "step": "- Look back [id: back]" },
    ]));
    assert_eq!(steps(&both.pc), [there("up", "Look at the sky"), there("back", "Look back")]);
    assert!(both.pc.plan("Town", &name).unwrap().answers.contains_key("up"));
    change(json!([
        { "action": "title", "title": "The sky" },
        { "action": "text", "text": "Go outside first." },
        { "action": "replace", "id": "back", "step": "- Look back\n  Ask: Is it blue?" },
        { "action": "add", "after": "back", "step": "- If no: Look again [id: again]" },
    ]));
    let plan = both.pc.plan("Town", &name).unwrap().plan;
    assert_eq!((plan.title.as_str(), plan.sections[0].about.as_str()), ("The sky", "Go outside first."));
    assert!(plan.steps().last().unwrap().only.is_some());
    change(json!([{ "action": "remove", "id": "again" }]));
    // What isn't here any more can't be changed, and that stops nothing.
    change(json!([{ "action": "replace", "id": "down", "step": "- Look at the ground" }]));
    assert_eq!((steps(&both.pc).len(), steps(&both.there).len()), (2, 3));
}

#[test]
fn a_round_sent_there_has_the_same_plans_here() {
    let both = Both::new();
    for (order, title) in [(1, "The sea"), (2, "The well")] {
        let text = format!("# {title}\nBranch: big-build\nRound: The big build\nOrder: {order}\n\n- Look at {title}\n");
        let reply = both.call("send_plan", &json!({ "project": "town", "plan": text })).2;
        // An older Dogear would put the second one in the place of the first, so it has to wait there.
        assert_eq!(serde_json::to_value(&reply.done[0]).unwrap()["needs"], 2);
        both.catch_up(&reply);
    }
    let names = |store: &Store| store.plans_in_order().into_iter().map(|plan| plan.name).collect::<Vec<_>>();
    assert_eq!(names(&both.pc), names(&both.there));
    assert_eq!(names(&both.pc).len(), 2);
}

#[test]
fn a_plan_that_is_replaced_there_is_in_the_archive_here_too() {
    let both = Both::new();
    let send = |title: &str| {
        let text = format!("# {title}\nBranch: {title}\n\n- Look at {title}\n");
        both.catch_up(&both.call("send_plan", &json!({ "project": "town", "plan": text })).2);
    };
    ["harbour", "sea"].into_iter().for_each(send);
    let changes = json!([{ "action": "replaced", "by": ["sea"] }]);
    let asked = json!({ "project": "Town", "plan": "harbour", "changes": changes });
    let (worked, said, reply) = both.call("change_plan", &asked);
    assert!(worked, "{said}");
    // The person deleted the new one meanwhile. It's in the archive all the same, and they can put it back.
    fs::remove_file(both.pc.plan("Town", "sea").unwrap().file).unwrap();
    both.catch_up(&reply);
    assert!([&both.pc, &both.there].iter().all(|store| store.plan("Town", "harbour").unwrap().archived));
}

#[test]
fn a_step_that_moved_there_has_your_answer_here_too() {
    let both = Both::new();
    for (name, steps) in [("harbour", "- Boats [id: boats]\n- Fish [id: fish]"), ("sea", "- Waves [id: waves]")] {
        let text = format!("# {name}\nBranch: {name}\n\n{steps}\n");
        both.catch_up(&both.call("send_plan", &json!({ "project": "town", "plan": text })).2);
    }
    // They answered it on the PC, and the cloud copy doesn't know that yet.
    both.pc.answer_step("Town", "harbour", "boats", Some((Verdict::Done, "Three")), true).unwrap();
    let changes =
        json!([{ "action": "move", "id": "boats", "to": "sea" }, { "action": "move", "id": "fish", "to": "sea" }]);
    let (worked, said, reply) =
        both.call("change_plan", &json!({ "project": "Town", "plan": "harbour", "changes": changes }));
    assert!(worked, "{said}");
    both.catch_up(&reply);
    let [here, there] = [&both.pc, &both.there].map(|store| store.plan("Town", "sea").unwrap());
    assert_eq!((here.plan.steps().count(), there.plan.steps().count()), (3, 3));
    assert_eq!(here.answers["boats"].text, "Three");
    assert!(both.pc.plan("Town", "harbour").unwrap().archived);
}

#[test]
fn a_round_that_changed_there_changes_here_too() {
    let both = Both::new();
    for (order, name) in [(1, "build"), (2, "harbour"), (3, "sea")] {
        let text = format!("# {name}\nBranch: {name}\nRound: Spring\nOrder: {order}\n\n- Look [id: look]\n");
        both.catch_up(&both.call("send_plan", &json!({ "project": "town", "plan": text })).2);
    }
    both.pc.answer_step("Town", "sea", "look", Some((Verdict::Done, "Blue")), true).unwrap();
    let asked = json!({
        "project": "Town", "round": "Spring", "except": ["build"], "version": "1.1", "not_ready": "it's being built",
        "new_name": "Summer"
    });
    let (worked, said, reply) = both.call("change_round", &asked);
    assert!(
        worked && said.contains("Changed 2 plans") && said.contains("still in the round with the old name"),
        "{said}"
    );
    // A Dogear from before this tool knows these.
    assert!(reply.done.len() == 2 && reply.done.iter().all(|done| matches!(done, Done::Changed { needs: None, .. })));
    both.catch_up(&reply);
    for store in [&both.pc, &both.there] {
        let about = |name: &str| {
            let plan = store.plan("Town", name).unwrap().plan;
            [plan.round, plan.version, plan.not_ready].join("/")
        };
        assert_eq!(
            ["build", "harbour", "sea"].map(about),
            ["Spring//", "Summer/1.1/it's being built", "Summer/1.1/it's being built"]
        );
    }
    assert_eq!(both.pc.plan("Town", "sea").unwrap().answers["look"].text, "Blue");
}

#[test]
fn whats_on_the_computer_is_said_as_dogear_sent_it() {
    let both = Both::new();
    let ask = || both.call("read_pc", &json!({ "project": "Town" }));
    let (worked, words, _) = ask();
    assert!(worked && words.contains("hasn't sent anything about Town's folder yet"), "{words}");
    // A newer Dogear can say more.
    let sent = json!({ "at": "2026-12-24T18:42:10+02:00", "folder": "D:\\Town", "more": 1,
        "git": { "branch": "rain", "commit": "3f9c2b7e", "uncommitted": 1, "files": ["lamps.txt (new)"] } });
    fs::write(both.there.root().join("Town/pc.json"), sent.to_string()).unwrap();
    let (worked, words, reply) = ask();
    for part in ["(2026-12-24 18:42 +02:00)", "has been off", "`rain`", "- lamps.txt (new)"] {
        assert!(worked && words.contains(part), "{part}: {words}");
    }
    assert!(reply.done.is_empty() && reply.wanted.is_empty());
}

#[test]
fn a_plans_pictures_have_a_stand_in_too() {
    let both = Both::new();
    let plan = "# Rain\nBranch: rain\n\n- Look at the lamps [id: lamps]\n";
    both.there.add_plan("Town", plan, Local::now()).unwrap();
    // The server has the files, and here is only what the answers say.
    let answers = json!({ "on": "", "steps": {}, "pictures": { "one.png": { "step": "lamps", "after": 0 } } });
    fs::write(both.there.root().join("Town/plans/rain.json"), answers.to_string()).unwrap();
    let (_, told, _) = both.call("read_results", &json!({ "project": "Town" }));
    let path = both.there.root().join("Town").join("plans").join("rain.pictures").join("one.png");
    assert!(told.contains(&format!("Picture: {}", path.display())), "{told}");
    let (worked, words, _) = both.call("see_pictures", &json!({ "note": path }));
    assert!(!worked && words.contains("can't be shown yet"), "{words}");

    let ask = |tool: &str| {
        let with = json!({ "name": tool, "arguments": { "note": path } });
        let message = json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": with });
        let there = |name: &str| (format!("Town/plans/rain.pictures/{name}"), 1);
        let files = BTreeMap::from([there("one.png"), there("one.png.small.jpg")]);
        let question = Question { message, code: "c0de".into(), fresh: "fresh".into(), files, coming: BTreeMap::new() };
        super::answer(both.there.root().to_path_buf(), question).unwrap().wanted
    };
    let there = |name: &str| format!("Town/plans/rain.pictures/{name}");
    assert_eq!(ask("see_pictures"), [Wanted::Picture { path: there("one.png.small.jpg") }]);
    assert_eq!(ask("get_files"), [Wanted::Link { path: there("one.png") }]);
}

#[test]
fn a_test_run_is_read_there_with_its_film() {
    let both = Both::new();
    both.there
        .add_plan("Town", "# Rain\nBranch: rain\n\n- Rain [id: rain]\n  Do: `weather rain`\n", Local::now())
        .unwrap();
    let run = json!({ "at": "2027-01-01T14:30:00Z", "ended": "2027-01-01T14:31:00Z", "on": "rain", "steps": [
        { "step": "rain", "film": "a.mp4", "seconds": 6.4, "moments": ["a-1.jpg"], "commands": [{ "command": "weather rain" }] }
    ] });
    let folder = both.there.root().join("Town").join("plans").join("rain.run");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("run.json"), run.to_string()).unwrap();
    let ask = |tool: &str, with: Value, files: &[&str]| {
        let message =
            json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": { "name": tool, "arguments": with } });
        let files = files.iter().map(|name| (format!("Town/plans/rain.run/{name}"), 1)).collect();
        let question = Question { message, code: "c0de".into(), fresh: "fresh".into(), files, coming: BTreeMap::new() };
        let reply = super::answer(both.there.root().to_path_buf(), question).unwrap();
        (reply.answer.unwrap()["result"]["content"].to_string(), reply.wanted)
    };
    let step = json!({ "project": "Town", "step": 1 });
    let there = |name: &str| format!("Town/plans/rain.run/{name}");
    let (words, wanted) = ask("read_run", step.clone(), &["a.mp4", "a-1.jpg"]);
    assert!(words.contains("Film, 6 s: "), "{words}");
    assert_eq!(wanted, [Wanted::Picture { path: there("a-1.jpg") }]);
    // They're only there for a month.
    let (words, wanted) = ask("read_run", step, &[]);
    assert!(words.contains("weather rain") && words.contains("can't be shown") && wanted.is_empty(), "{words}");
    let film = json!({ "note": folder.join("a.mp4") });
    assert_eq!(ask("get_files", film.clone(), &["a.mp4"]).1, [Wanted::Link { path: there("a.mp4") }]);
    assert!(ask("see_pictures", film, &["a.mp4"]).0.contains("isn't a picture"));
}

#[test]
fn a_page_of_the_wiki_comes_over_with_its_picture() {
    let both = Both::new();
    let page = |more: &str| format!("# The well\nPage: well\nKind: Places\n{more}\n## Leads to\n- [[ana]]\n");
    let send = |text: &str| both.call("send_pages", &json!({ "project": "Town", "pages": [text] }));
    let text = page("Picture: fresh-0-well.png: By day\n");
    let (worked, words, _) = send(&text);
    assert!(!worked && words.contains("Line 4: There's no file called") && words.contains("`send_files`"), "{words}");
    let sent = both.folder.path().join("cloud/sent");
    fs::create_dir_all(&sent).unwrap();
    fs::write(sent.join("fresh-0-well.png"), PNG).unwrap();
    fs::write(sent.join("fresh-1-words.png"), "words").unwrap();
    let (worked, words, reply) = send(&text);
    assert!(worked && words.contains("- New: `well`"), "{words}");
    assert_eq!(reply.done[0].files(), ["fresh-0-well.png"]);
    both.catch_up(&reply);
    assert_eq!(both.pc.page_text("Town", "well").unwrap(), text);
    assert_eq!(fs::read(both.pc.wiki_picture("Town", "well", "fresh-0-well.png").unwrap()).unwrap(), PNG);
    let (worked, words, _) = send(&page("Picture: fresh-1-words.png\n"));
    assert!(!worked && words.contains("\"fresh-1-words.png\" isn't a PNG"), "{words}");
    let change = json!({ "project": "Town", "page": "well", "version": "0.5", "pictures": [] });
    let (worked, words, reply) = both.call("change_page", &change);
    assert!(worked, "{words}");
    both.catch_up(&reply);
    assert_eq!(both.pc.page("Town", "well").unwrap().page.version, "0.5");
    assert!(both.pc.wiki_picture("Town", "well", "fresh-0-well.png").is_none());
    both.catch_up(&both.call("remove_page", &json!({ "project": "Town", "page": "well" })).2);
    assert!(both.pc.page("Town", "well").unwrap().archived);
}

#[test]
fn test_cases_come_over_with_what_was_said_about_them() {
    let both = Both::new();
    let did = |tool: &str, with: Value| {
        let (worked, words, reply) = both.call(tool, &with);
        assert!(worked, "{words}");
        both.catch_up(&reply);
        // The server may not hear that it was done.
        both.catch_up(&reply);
        both.pc.case("Town", "well").unwrap()
    };
    let plan = "# Well\nVersion: 0.4\n- Go to the well [id: go]\n- Drink [id: drink]\n";
    for store in [&both.pc, &both.there] {
        let plan = store.add_plan("Town", plan, "2026-12-31T10:00:00Z".parse().unwrap()).unwrap().name;
        for key in ["go", "drink"] {
            store.answer_step("Town", &plan, key, Some((Verdict::Done, "")), true).unwrap();
        }
    }
    let plan = both.pc.plans().remove(0).name;
    let text = "# The well\nCase: well\nType: Look\nPart: Streets";
    let case = did(
        "send_cases",
        json!({ "project": "Town", "cases": [{ "text": text, "from_plan": plan }], "new_types": ["Look"], "new_parts": ["Streets"] }),
    );
    assert_eq!((case.steps.len(), case.results.len(), case.worked.unwrap().version.as_str()), (2, 1, "0.4"));
    let case = did("label_cases", json!({ "project": "Town", "cases": [{ "case": "well", "about": "Ana" }] }));
    assert_eq!(case.about.who, "Ana");
    let case = did("test_again", json!({ "project": "Town", "cases": ["well"], "why": "It's deeper" }));
    assert_eq!(case.why, "It's deeper");
    assert!(did("remove_case", json!({ "project": "Town", "case": "well" })).archived);
}
