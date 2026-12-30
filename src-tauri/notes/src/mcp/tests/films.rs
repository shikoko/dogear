//! Films an AI sends for the person to look at, and what it hears about them.

use super::waits::{how, wait_with};
use super::*;
use crate::film_frame::tests::film as mp4;
use crate::films::{FilmAnswer, Moment};

const NAME: &str = "the-dog-jumps";

fn agent() -> Agent {
    let mut agent = Agent::new();
    agent.note("Town", "The door is stuck", 0.0);
    agent
}

fn film(agent: &Agent, title: &str, made: &str) -> Value {
    let video = agent.folder.path().join(format!("{made}.mp4"));
    fs::write(&video, mp4(made)).unwrap();
    json!({ "title": title, "look": format!("Is it {made}?"), "video": video })
}

fn send(agent: &Agent, films: &[Value]) -> (bool, String) {
    agent.call("send_films", json!({ "project": "town", "films": films }))
}

fn has(said: &str, parts: &[&str]) {
    for part in parts {
        assert!(said.contains(part), "{part}\n\n{said}");
    }
}

/// A note on the film, as the page makes one.
fn note_on(agent: &Agent, version: usize, seconds: f64, text: &str) -> String {
    let moment = Moment { version, seconds, frame: 49, ..Moment::default() };
    let film = Some(agent.store.moment("Town", NAME, moment).unwrap());
    let note = Note { text: text.into(), film, picture: "picture.png".into(), ..Note::default() };
    agent.store.create("Town", &note, Local::now()).unwrap().id
}

fn words(answer: &Value) -> String {
    let result = if answer["result"].is_object() { &answer["result"] } else { answer };
    result["content"][0]["text"].as_str().unwrap_or_default().to_string()
}

#[test]
fn a_film_is_sent_and_its_newer_version_keeps_the_older_one() {
    let agent = agent();
    let (worked, said) = send(&agent, &[film(&agent, "The dog jumps", "slow"), film(&agent, "Rain", "wet")]);
    assert!(worked, "{said}");
    has(&said, &["\n- `the-dog-jumps`\n- `rain`", "`wait_for_person`"]);
    let (_, said) = send(&agent, &[film(&agent, "The dog jumps", "slow")]);
    has(&said, &["still version 1"]);
    let mut renamed = film(&agent, "The dog jumps off", "fast");
    renamed["film"] = json!("`the-dog-jumps`");
    has(&send(&agent, &[renamed]).1, &["`the-dog-jumps`: version 2"]);
    let (_, said) = agent.call("read_films", json!({ "project": "Town", "film": NAME }));
    has(&said, &["\"The dog jumps off\"", "Version 2, sent at", "You asked: Is it fast?", "Version 1, sent at"]);
    assert!(!said.contains("rain"), "{said}");
}

#[test]
fn a_mistake_in_one_film_doesnt_hold_up_the_others() {
    let agent = agent();
    let missing = json!({ "title": "Snow", "look": "Is it white?", "video": "/nowhere/snow.mp4" });
    let (worked, said) = send(&agent, &[missing.clone(), film(&agent, "Rain", "wet")]);
    assert!(worked, "{said}");
    has(&said, &["1 of the 2 films aren't saved", "- `Snow`: ", "- `rain`"]);
    assert!(
        !send(&agent, std::slice::from_ref(&missing)).0
            && !send(&agent, &[missing.clone(), missing]).0
            && !send(&agent, &[]).0
    );
    let mut unknown = film(&agent, "Rain", "wetter");
    unknown["film"] = json!("reign");
    has(&send(&agent, &[unknown]).1, &["There's no film called \"reign\"", "`rain`"]);
}

#[test]
fn a_note_on_a_film_says_which_moment_of_it() {
    let agent = agent();
    send(&agent, &[film(&agent, "The dog jumps", "slow")]);
    let id = note_on(&agent, 1, 2.0, "The paws slide");
    let moment = "the film `the-dog-jumps` (\"The dog jumps\"), version 1, at 2.00 s, frame 49";
    let (_, said) = agent.call("read_films", json!({ "project": "Town" }));
    has(
        &said,
        &[
            "They made a note on it, and haven't said yet that they're through with it.",
            "- At 2.00 s, frame 49, `Town/",
            "The paws slide",
        ],
    );
    // That didn't take it.
    assert_eq!(agent.store.one("Town", &id).unwrap().note.status, Status::New);
    let (_, said) = agent.call("read_note", json!({ "note": id }));
    has(&said, &[&format!("**Preview film:** {moment}"), "the film at that moment", "`send_films`", "`is_preview`"]);
    assert!(!said.contains("**App:**") && !said.contains("doesn't tell Dogear"), "{said}");
    let page = fs::read_to_string(agent.store.folder("Town", &id).unwrap().join("note.md")).unwrap();
    has(&page, &[moment, "`fix.mp4`", "`fixIsPreview`"]);
}

#[test]
fn a_wait_ends_when_a_film_looks_right() {
    let agent = agent();
    send(&agent, &[film(&agent, "The dog jumps", "slow"), film(&agent, "Rain", "wet")]);
    let asked = json!({ "project": "Town", "films": [NAME, "rain"] });
    // It doesn't need a plan.
    let one = wait_with(&agent, asked.clone());
    assert_eq!(one["status"], json!("working"), "{one}");
    note_on(&agent, 1, 2.0, "The paws slide");
    assert_eq!(how(&agent, &one)["status"], json!("working"), "it didn't ask for the notes");
    agent.store.answer_film("Town", NAME, 1, Some(FilmAnswer::Right)).unwrap();
    let said = words(&how(&agent, &one));
    has(&said, &["the film `the-dog-jumps` (\"The dog jumps\"), version 1, looks right"]);
    assert!(!said.contains("rain"), "{said}");
    // It's only told once.
    let two = wait_with(&agent, asked.clone());
    assert_eq!(how(&agent, &two)["status"], json!("working"));
    // A newer version has to be looked at again.
    send(&agent, &[film(&agent, "The dog jumps", "fast")]);
    assert_eq!(how(&agent, &two)["status"], json!("working"));
    agent.store.answer_film("Town", NAME, 2, Some(FilmAnswer::Right)).unwrap();
    has(&words(&how(&agent, &two)), &["version 2, looks right"]);
    // What was said before the wait is told right away.
    agent.store.answer_film("Town", "rain", 1, Some(FilmAnswer::Right)).unwrap();
    has(&words(&wait_with(&agent, asked.clone())), &["`rain`"]);
    has(&words(&wait_with(&agent, asked)), &["nothing to wait for"]);
}

#[test]
fn a_wait_ends_when_a_film_needs_changes_and_says_what_they_are() {
    let agent = agent();
    send(&agent, &[film(&agent, "The dog jumps", "slow")]);
    note_on(&agent, 1, 3.0, "The tail goes through the wall");
    send(&agent, &[film(&agent, "The dog jumps", "fast")]);
    let asked = json!({ "project": "Town", "films": [NAME] });
    let one = wait_with(&agent, asked.clone());
    note_on(&agent, 2, 2.0, "The paws slide");
    note_on(&agent, 2, 1.0, "It's too high");
    assert_eq!(how(&agent, &one)["status"], json!("working"), "they're still at it");
    agent.store.answer_film("Town", NAME, 2, Some(FilmAnswer::Wrong)).unwrap();
    let said = words(&how(&agent, &one));
    has(&said, &["(\"The dog jumps\"), version 2, needs changes", "`read_note`"]);
    let [high, slide] =
        ["- At 1.00 s, frame 49, `Town/", "- At 2.00 s, frame 49, `Town/"].map(|it| said.find(it).unwrap());
    assert!(high < slide && !said.contains("The tail") && !said.contains("The door"), "{said}");
    has(&agent.call("read_films", json!({ "project": "Town" })).1, &["**The person says that it needs changes**"]);
    has(&words(&wait_with(&agent, asked.clone())), &["nothing to wait for"]);
    // They take it back, and say it again without a note.
    send(&agent, &[film(&agent, "The dog jumps", "faster")]);
    agent.store.answer_film("Town", NAME, 3, Some(FilmAnswer::Wrong)).unwrap();
    agent.store.answer_film("Town", NAME, 3, None).unwrap();
    let two = wait_with(&agent, asked);
    assert_eq!(how(&agent, &two)["status"], json!("working"));
    agent.store.answer_film("Town", NAME, 3, Some(FilmAnswer::Wrong)).unwrap();
    let said = words(&how(&agent, &two));
    has(
        &said,
        &["version 3, needs changes. They made no new note", "\n- Version 2, at 1.00 s", "\n- Version 1, at 3.00 s"],
    );
    for listed in agent.store.list() {
        agent.store.close("Town", &listed.id).unwrap();
    }
    send(&agent, &[film(&agent, "The dog jumps", "fastest")]);
    let three = wait_with(&agent, json!({ "project": "Town", "films": [NAME] }));
    agent.store.answer_film("Town", NAME, 4, Some(FilmAnswer::Wrong)).unwrap();
    has(&words(&how(&agent, &three)), &["version 4, needs changes", "ask them what's wrong"]);
}

#[test]
fn a_wait_for_films_can_have_the_notes_on_them_too() {
    let agent = agent();
    send(&agent, &[film(&agent, "The dog jumps", "slow")]);
    let asked = json!({ "project": "Town", "films": [NAME], "notes": true });
    has(&words(&wait_with(&agent, asked.clone())), &["The door is stuck"]);
    let one = wait_with(&agent, asked.clone());
    note_on(&agent, 1, 2.0, "The paws slide");
    // It says so at once, and the note comes with it.
    agent.store.answer_film("Town", NAME, 1, Some(FilmAnswer::Right)).unwrap();
    let said = words(&how(&agent, &one));
    has(&said, &["looks right", ", on the film `the-dog-jumps` (\"The dog jumps\"), version 1, at 2.00 s, frame 49"]);
    // One it read about itself isn't news.
    let two = wait_with(&agent, asked);
    send(&agent, &[film(&agent, "The dog jumps", "fast")]);
    agent.store.answer_film("Town", NAME, 2, Some(FilmAnswer::Right)).unwrap();
    agent.call("read_films", json!({ "project": "Town" }));
    assert_eq!(how(&agent, &two)["status"], json!("working"));
    agent.store.bin_film("Town", NAME).unwrap();
    assert_eq!(how(&agent, &two)["status"], json!("working"), "it still waits for notes");
}

#[test]
fn a_film_that_isnt_there_cant_be_waited_for() {
    let agent = agent();
    let (worked, said) = agent.call("read_films", json!({ "project": "Town" }));
    assert!(worked && said.contains("There are no films"), "{said}");
    let said = words(&wait_with(&agent, json!({ "project": "Town", "films": ["jump"] })));
    has(&said, &["There's no film \"jump\""]);
}
