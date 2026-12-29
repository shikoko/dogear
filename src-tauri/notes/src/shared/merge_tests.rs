use serde_json::{Value, json};

use super::*;

type Merge = fn(&str, &str, &str) -> Result<String>;

fn merged(how: Merge, before: &Value, here: &Value, there: &Value) -> Value {
    let text = how(&before.to_string(), &here.to_string(), &there.to_string()).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// `before`, with these fields as they are in `changes`. Null takes one out.
fn with(before: &Value, changes: &Value) -> Value {
    let mut after = before.clone();
    for (name, value) in changes.as_object().unwrap() {
        match value {
            Value::Null => drop(after.as_object_mut().unwrap().remove(name)),
            value => after[name] = value.clone(),
        }
    }
    after
}

fn both(how: Merge, before: &Value, here: &Value, there: &Value) -> Value {
    merged(how, before, &with(before, here), &with(before, there))
}

const NOTES: Merge = |before, here, there| notes(before, here, there, "now", 2);

#[test]
fn what_each_side_changed_in_a_note_stays() {
    let note = json!({ "text": "The door is stuck", "status": "claude", "added": [{ "text": "Once" }], "newer": 1 });
    let here = json!({ "added": [{ "text": "Once" }, { "text": "From here" }], "unread": true });
    let there =
        json!({ "added": [{ "text": "Once" }, { "text": "From there" }], "status": "check", "fix": "Oiled it" });
    let added = json!([{ "text": "Once" }, { "text": "From there" }, { "text": "From here" }]);
    let after = json!({ "added": added, "unread": true, "status": "check", "fix": "Oiled it" });
    assert_eq!(both(NOTES, &note, &here, &there), with(&note, &after));
    assert_eq!(both(NOTES, &note, &json!({}), &there), with(&note, &there));
    assert_eq!(both(NOTES, &note, &here, &json!({})), with(&note, &here));
    assert_eq!(both(NOTES, &note, &here, &here), with(&note, &here));
}

#[test]
fn a_note_that_someone_saw_go_wrong_isnt_fixed() {
    let note = json!({ "text": "Stuck", "status": "check", "fix": "Oiled it", "fixPicture": "fix.png" });
    let fixed = json!({ "status": "fixed", "fixedAt": "today" });
    let wrong = [json!({ "fix": "Oiled it", "fixPicture": "fix-1.png", "text": "Still stuck" })];
    let back = json!({ "status": "claude", "fix": "", "fixPicture": null, "stillWrong": wrong });
    assert_eq!(both(NOTES, &note, &fixed, &back), with(&note, &back));
    assert_eq!(both(NOTES, &note, &back, &fixed), with(&note, &back));
}

#[test]
fn a_note_that_was_fixed_and_answered_at_once_is_fixed() {
    let note = json!({ "text": "Stuck", "status": "claude" });
    let fixed = json!({ "status": "fixed", "fixedAt": "today" });
    let answered = json!({ "status": "check", "fix": "Oiled it" });
    let after = with(&with(&note, &answered), &fixed);
    assert_eq!(both(NOTES, &note, &fixed, &answered), after);
    assert_eq!(both(NOTES, &note, &answered, &fixed), after);
}

#[test]
fn words_that_both_changed_are_both_kept() {
    let note = json!({ "text": "Stuck", "status": "new" });
    let after = both(NOTES, &note, &json!({ "text": "From here" }), &json!({ "text": "From there" }));
    assert_eq!(after["text"], "From there");
    assert_eq!(after["added"], json!([{ "text": "From here", "at": "now", "tries": 0, "by": 2 }]));
    // Without what it was before, only what differs is there twice.
    let after = merged(NOTES, &json!({}), &json!({ "text": "Same", "status": "new" }), &note);
    assert_eq!((&after["text"], &after["added"][0]["text"]), (&json!("Stuck"), &json!("Same")));
    assert_eq!(merged(NOTES, &json!({}), &note, &note), note);
}

#[test]
fn a_picture_that_both_drew_on_is_as_it_is_there() {
    let note = json!({ "text": "Stuck", "marks": [1] });
    let there = json!({ "marks": [1, 3], "markedPicture": "marked.png" });
    assert_eq!(both(NOTES, &note, &json!({ "marks": [1, 2] }), &there), with(&note, &there));
}

#[test]
fn answers_to_different_steps_come_together() {
    let done = json!({ "verdict": "done" });
    let plan = json!({ "on": "two", "went": "2026-12-29T10:00:00+00:00", "steps": { "one": done } });
    let here = json!({ "steps": { "one": done, "two": done }, "on": "three", "went": "2026-12-29T10:05:00+00:00" });
    let there = json!({ "steps": { "one": done, "four": done }, "on": "five", "went": "2026-12-29T11:04:00+01:00" });
    let after = both(answers, &plan, &here, &there);
    assert_eq!(after["steps"], json!({ "one": done, "two": done, "four": done }));
    assert_eq!((&after["on"], &after["went"]), (&json!("three"), &here["went"]), "the later one");
}

#[test]
fn two_answers_to_one_step_are_both_kept() {
    let plan = json!({ "on": "", "steps": {} });
    let here =
        json!({ "steps": { "one": { "verdict": "wrong", "text": "Too dark", "before": [{ "verdict": "done" }] } } });
    let there = json!({ "steps": { "one": { "verdict": "done" } } });
    let before = json!([{ "verdict": "done" }, { "verdict": "wrong", "text": "Too dark" }]);
    let after = both(answers, &plan, &here, &there);
    assert_eq!(after["steps"]["one"], json!({ "verdict": "done", "before": before }));
    // The same answer is one, and the agent was told it.
    let told = json!({ "steps": { "one": { "verdict": "done", "told": true } } });
    assert_eq!(both(answers, &plan, &told, &there)["steps"], told["steps"]);
}

#[test]
fn an_answer_that_was_taken_back_goes_unless_its_a_new_one() {
    let plan = json!({ "steps": { "one": { "verdict": "done" }, "two": { "verdict": "done" } } });
    let here = json!({ "steps": { "two": { "verdict": "done" } } });
    let there = json!({ "steps": { "one": { "verdict": "wrong", "text": "No" }, "two": { "verdict": "done" } } });
    assert_eq!(both(answers, &plan, &here, &json!({}))["steps"], here["steps"]);
    assert_eq!(both(answers, &plan, &here, &there)["steps"], there["steps"]);
}

#[test]
fn looking_at_a_step_changes_nothing_for_the_others() {
    let plan = json!({ "on": "two", "steps": { "one": { "verdict": "done" } } }).to_string();
    let looked =
        json!({ "on": "one", "went": "now", "begun": "1", "steps": { "one": { "verdict": "done" } } }).to_string();
    let answered = json!({ "on": "two", "steps": {} }).to_string();
    assert!(is_only_the_place(&plan, &looked) && !is_only_the_place(&plan, &answered));
    assert!(is_only_the_place("", &answered) && !is_only_the_place("", &looked));
}

#[test]
fn a_film_has_what_both_said_and_the_version_that_came_first() {
    let film = json!({ "title": "A dog", "versions": [{ "file": "1.mp4" }] });
    let right = json!({ "versions": [{ "file": "1.mp4", "rightAt": "today" }] });
    let newer = json!({ "versions": [{ "file": "1.mp4" }, { "file": "2.mp4", "at": "there" }] });
    let after = json!([{ "file": "1.mp4", "rightAt": "today" }, { "file": "2.mp4", "at": "there" }]);
    assert_eq!(both(films, &film, &right, &newer)["versions"], after);
    assert_eq!(both(films, &film, &newer, &right)["versions"], after);
    let own = json!({ "versions": [{ "file": "1.mp4" }, { "file": "2.mp4", "at": "here" }] });
    assert_eq!(both(films, &film, &own, &newer)["versions"], newer["versions"]);
}

#[test]
fn everyones_answers_to_the_same_plan_stay_apart() {
    let said = |verdict: &str, at: &str| json!({ "verdict": verdict, "at": format!("2026-03-12T10:{at}:00+00:00") });
    let own = |steps: Value| json!({ "on": "walk", "steps": steps });
    let before = json!({ "steps": {}, "each": { "1": own(json!({ "walk": said("done", "00") })) } });
    let here = json!({ "each": { "1": own(json!({ "walk": said("wrong", "05") })) } });
    // Somebody else told Claude how it went, and Tom began.
    let mut told = said("done", "00");
    told["told"] = json!(true);
    let there =
        json!({ "each": { "1": own(json!({ "walk": told })), "3": own(json!({ "walk": said("done", "04") })) } });
    let after = json!({ "each": {
        "1": own(json!({ "walk": said("wrong", "05") })), "3": own(json!({ "walk": said("done", "04") }))
    } });
    assert_eq!(both(answers, &before, &here, &there), with(&before, &after));
    assert_eq!(both(answers, &before, &there, &here), with(&before, &after));
    let looked = with(
        &before,
        &json!({ "each": {
        "1": { "on": "run", "went": "now", "steps": { "walk": said("done", "00") } }, "2": { "on": "run", "steps": {} }
    } }),
    );
    assert!(is_only_the_place(&before.to_string(), &looked.to_string()));
    assert!(!is_only_the_place(&before.to_string(), &with(&before, &here).to_string()));
}
