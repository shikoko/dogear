//! An AI that waits for the notes the person makes, too.

use std::fs::File;

use super::waits::{how, wait_with};
use super::*;

const PLAN: &str = "# Rain\nBranch: rain\n- Build\n- Stop: Tell me\n- Look up\n";

/// Asks for the notes, and for nothing else but the project.
fn wait(agent: &Agent) -> Value {
    wait_with(agent, json!({ "project": "Town", "notes": true }))
}

fn words(answer: &Value) -> String {
    let result = if answer["result"].is_object() { &answer["result"] } else { answer };
    result["content"][0]["text"].as_str().unwrap_or_default().to_string()
}

fn is_waiting(answer: &Value) -> bool {
    answer["status"] == json!("working")
}

/// As if the note was last written this many minutes ago.
fn written(agent: &Agent, note: &str, minutes: u64) {
    let file = File::options().append(true).open(agent.folder.path().join(note).join("note.json")).unwrap();
    file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(minutes * 60)).unwrap();
}

fn change(agent: &Agent, note: &str, change: impl FnOnce(&mut Note)) {
    let (project, id) = note.split_once('/').unwrap();
    agent.store.change(project, id, change).unwrap();
}

/// A project without notes or plans, which is there because its app is on the list.
fn agent() -> Agent {
    let agent = Agent::new();
    let mut settings = Settings::default();
    settings.add("town.exe", "Town").unwrap();
    settings::save(agent.folder.path(), &settings).unwrap();
    agent
}

#[test]
fn a_wait_ends_with_a_note_once_its_all_there() {
    let mut agent = agent();
    let one = wait(&agent);
    assert!(is_waiting(&one), "{one}");
    let note = agent.note("Town", "The lamps are too dark\nand they flicker", 0.0);
    change(&agent, &note, |note| note.saving = true);
    written(&agent, &note, 2);
    assert!(is_waiting(&how(&agent, &one)), "its picture is still being saved");
    change(&agent, &note, |note| note.saving = false);
    assert!(is_waiting(&how(&agent, &one)), "the person may be about to make another one");
    written(&agent, &note, 2);
    let over = how(&agent, &one);
    let said = words(&over);
    for part in [&note, "They made a note", "  > The lamps are too dark\n  > and they flicker", "`read_note`"] {
        assert!(said.contains(part), "{part}\n\n{said}");
    }
    assert_eq!(how(&agent, &one), over);
    // Nobody has taken it, and it isn't told twice.
    assert_eq!(agent.store.list()[0].note.status, Status::New);
    assert!(is_waiting(&wait(&agent)));
}

#[test]
fn notes_made_close_together_are_told_in_one_go() {
    let mut agent = agent();
    let one = wait(&agent);
    let notes = ["Too dark", "Too loud", "Too slow"].map(|text| agent.note("Town", text, 0.0));
    agent.note("Village", "Another project's", 0.0);
    written(&agent, &notes[0], 3);
    written(&agent, &notes[1], 2);
    assert!(is_waiting(&how(&agent, &one)));
    written(&agent, &notes[2], 1);
    let said = words(&how(&agent, &one));
    assert!(said.contains("They made 3 notes") && !said.contains("Another project's"), "{said}");
    let at = notes.each_ref().map(|note| said.find(note.as_str()).unwrap());
    assert!(at.is_sorted(), "the oldest is first: {said}");

    // If they go on and on, the first one isn't held up for longer than this.
    let two = wait(&agent);
    let first = agent.note("Town", "And too cold", 0.0);
    agent.note("Town", "And too far", 0.0);
    written(&agent, &first, 5);
    assert!(words(&how(&agent, &two)).contains("They made 2 notes"));
}

#[test]
fn a_note_made_between_two_waits_is_told_right_away() {
    let mut agent = agent();
    let before = agent.note("Town", "Before the first wait", 0.0);
    assert!(words(&wait(&agent)).contains(&before));
    let between = agent.note("Town", "Only just made", 0.0);
    let filming = agent.note("Town", "Still being saved", 4.0);
    let said = words(&wait(&agent));
    assert!(said.contains(&between) && !said.contains(&filming) && !said.contains(&before), "{said}");
    // An older Dogear doesn't write down that it's saving. The next wait has the rest.
    change(&agent, &filming, |note| note.clip = "clip.mp4".into());
    assert!(words(&wait(&agent)).contains(&filming));
    assert!(is_waiting(&wait(&agent)));
}

#[test]
fn a_picture_that_never_comes_doesnt_keep_a_note_back() {
    let mut agent = agent();
    let one = wait(&agent);
    let note = agent.note("Town", "Dogear was stopped", 4.0);
    let long_ago = (Local::now() - TimeDelta::minutes(31)).to_rfc3339();
    change(&agent, &note, |note| (note.saving, note.at) = (true, long_ago));
    written(&agent, &note, 31);
    let said = words(&how(&agent, &one));
    assert!(said.contains(&note) && said.contains("Its picture or its video isn't there."), "{said}");
}

#[test]
fn a_note_says_where_in_a_plan_it_belongs() {
    let mut agent = agent();
    agent.store.add_plan("Town", PLAN, Local::now()).unwrap();
    let one = wait(&agent);
    let note = Note { text: "It isn't raining".into(), ..Note::default() };
    agent.store.wrong_at("Town", "rain", "look up", &note, Local::now()).unwrap();
    let other = agent.note("Town", "The lamps are too dark", 0.0);
    // A stop doesn't wait for more notes, and brings the ones there are.
    agent.store.answer_step("Town", "rain", "build", Some((Verdict::Done, "")), true).unwrap();
    let said = words(&how(&agent, &one));
    assert!(said.contains("They're at a stop: \"Tell me\"") && said.contains("They made 2 notes"), "{said}");
    assert!(said.contains(", at \"Look up\" in the test plan `rain` (\"Rain\")\n  > It isn't raining"), "{said}");
    assert!(said.contains(&format!("- `{other}`\n  > The lamps are too dark")), "{said}");
}

#[test]
fn one_that_came_back_is_told_each_time() {
    let mut agent = agent();
    let note = agent.note("Town", "Too dark", 0.0);
    let id = note.split_once('/').unwrap().1.to_string();
    let plan = format!("# Lamps\nBranch: lamps\n- Look at the lamps [note: {id}]\n- Look up\n");
    agent.store.add_plan("Town", &plan, Local::now()).unwrap();
    let fix = |agent: &Agent| change(agent, &note, |note| (note.status, note.fix) = (Status::Check, "A lamp".into()));
    fix(&agent);
    let one = wait(&agent);
    assert!(is_waiting(&one), "{one}");
    let wrong = |agent: &Agent, text: &str| {
        let said = Note { text: text.into(), saving: true, ..Note::default() };
        agent.store.wrong_at("Town", "lamps", "look at the lamps", &said, Local::now()).unwrap();
        written(agent, &note, 2);
    };
    wrong(&agent, "Still dark");
    assert!(is_waiting(&how(&agent, &one)), "its new picture is still being saved");
    change(&agent, &note, |note| note.saving = false);
    written(&agent, &note, 2);
    let said = words(&how(&agent, &one));
    let came_back =
        ", which came back: it's still wrong, at \"Look at the lamps\" in the test plan `lamps` (\"Lamps\")";
    assert!(said.contains(came_back) && said.contains("  > Still dark"), "{said}");

    let two = wait(&agent);
    fix(&agent);
    wrong(&agent, "Now it's too bright");
    change(&agent, &note, |note| note.saving = false);
    // The AI looked for itself, so it needn't hear of it.
    assert!(agent.call("read_note", json!({ "note": note })).1.contains("too bright"));
    written(&agent, &note, 2);
    assert!(is_waiting(&how(&agent, &two)) && is_waiting(&wait(&agent)));
}

#[test]
fn nobody_hears_of_a_note_without_asking() {
    let mut agent = agent();
    agent.store.add_plan("Town", PLAN, Local::now()).unwrap();
    let asked = json!({ "project": "Town" });
    let one = wait_with(&agent, asked.clone());
    let note = agent.note("Town", "The lamps are too dark", 0.0);
    written(&agent, &note, 10);
    assert!(is_waiting(&how(&agent, &one)) && is_waiting(&wait_with(&agent, asked)));
    // One that was taken isn't new to anybody.
    let taken = agent.note("Town", "Taken", 0.0);
    assert!(agent.call("read_note", json!({ "note": taken })).0);
    let said = words(&wait(&agent));
    assert!(said.contains(&note) && !said.contains(&taken), "{said}");
}

#[test]
fn an_ai_whose_program_cant_wait_hears_of_them_when_it_asks() {
    let mut agent = agent();
    let asked = json!({ "project": "Town", "notes": true });
    let (worked, said) = agent.call("wait_for_person", asked.clone());
    assert!(worked && said.contains("can't wait for this") && said.contains("made a note"), "{said}");
    let note = agent.note("Town", "Too dark", 0.0);
    assert!(agent.call("wait_for_person", asked).1.contains(&note));
}
