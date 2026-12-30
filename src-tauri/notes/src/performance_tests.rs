//! How fast an app ran, from its live file to what an AI reads.

use chrono::Local;
use serde_json::{Map, Value, json};

use super::Performance;
use crate::note::{Again, Note, Status};
use crate::store::Store;

fn of(said: &Value) -> Performance {
    Performance::of(said.as_object().unwrap())
}

fn gpu(ms: f64) -> Map<String, Value> {
    [("gpuMs".to_string(), ms.into())].into_iter().collect()
}

#[test]
fn it_says_all_that_the_app_measured() {
    let all = json!({
        "level": "Town", "framesPerSecond": 61.72, "longestFrameMs": 48, "frameMs": 16.2, "gameMs": 9.84, "drawMs": 7.0,
        "gpuMs": 15.6, "inFront": true,
    });
    let words = "61.7 frames a second, frame 16.2 ms, game 9.8 ms, draw 7 ms, GPU 15.6 ms, longest frame of the last 10 \
                 seconds 48 ms";
    assert_eq!(of(&all).in_words(), words);
    assert!(of(&all).has("gpuMs") && !of(&all).has("level"));
    assert_eq!(of(&json!({ "gpuMs": 15.6 })).in_words(), "GPU 15.6 ms");
}

#[test]
fn what_isnt_a_number_is_left_out() {
    for said in [json!({}), json!({ "inFront": false }), json!({ "gpuMs": 0, "frameMs": "16", "gameMs": null })] {
        assert!(of(&said).is_empty() && of(&said).in_words().is_empty(), "{said}");
    }
    assert_eq!(of(&json!({ "gpuMs": 9, "inFront": "no" })), of(&json!({ "gpuMs": 9 })));
}

#[test]
fn numbers_from_behind_another_window_arent_trusted() {
    let words = of(&json!({ "framesPerSecond": 3, "inFront": false })).in_words();
    assert!(words.starts_with("3 frames a second. Don't trust these numbers"), "{words}");
    let seen_behind = |said: Value| {
        let mut said = said.as_object().unwrap().clone();
        Performance::was_behind(&mut said);
        Value::Object(said)
    };
    assert_eq!(seen_behind(json!({ "framesPerSecond": 3 })), json!({ "framesPerSecond": 3, "inFront": false }));
    // The app says it was in front all the while, and one without numbers has nothing to doubt.
    for said in [json!({ "framesPerSecond": 60, "inFront": true }), json!({ "level": "Town" })] {
        assert_eq!(seen_behind(said.clone()), said);
    }
}

#[test]
fn an_app_that_just_came_to_the_front_isnt_blamed_for_before() {
    let after = |said: Value| {
        let mut said = said.as_object().unwrap().clone();
        Performance::came_to_front(&mut said);
        Value::Object(said)
    };
    assert_eq!(after(json!({ "framesPerSecond": 60, "longestFrameMs": 330 })), json!({ "framesPerSecond": 60 }));
    let knows = json!({ "longestFrameMs": 20, "inFront": true });
    assert_eq!(after(knows.clone()), knows);
}

#[test]
fn a_note_keeps_them_in_its_file_whatever_else_is_there() {
    let again = Again { text: "Still slow".into(), performance: Performance::of(&gpu(20.0)), ..Again::default() };
    let note = Note { text: "Slow".into(), still_wrong: vec![again], ..Note::default() };
    let written = serde_json::to_string(&note).unwrap();
    assert!(written.contains(r#""performance":{"gpuMs":20.0}"#), "{written}");
    assert_eq!(serde_json::from_str::<Note>(&written).unwrap(), note);
    assert!(!serde_json::to_string(&Again::default()).unwrap().contains("performance"));
    for odd in ["7", "null", r#"{ "gpuMs": "?" }"#] {
        let note: Note =
            serde_json::from_str(&format!(r#"{{ "stillWrong": [{{ "text": "Hi", "performance": {odd} }}] }}"#))
                .unwrap();
        assert!(note.still_wrong[0].performance.is_empty(), "{odd}");
    }
}

#[test]
fn results_have_the_numbers_of_each_note() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::new(folder.path().to_path_buf());
    let note = |text: &str, ms: f64| Note { text: text.into(), place: gpu(ms), ..Note::default() };
    let bench = store.create("Town", &note("Slow at the bench", 30.0), Local::now()).unwrap().id;
    store.change("Town", &bench, |it| (it.status, it.fix) = (Status::Check, "Moved it".into())).unwrap();
    let plan = format!("- The harbour\n- The bench [note: {bench}]\n- Walk");
    let name = store.add_plan("Town", &plan, Local::now()).unwrap().name;
    let wrong = |key: &str, note: &Note| store.wrong_at("Town", &name, key, note, Local::now()).unwrap();
    wrong("the harbour", &note("Slow by the boats", 21.5));
    wrong("the bench", &note("Still slow", 25.0));
    let aside = Note { plan: name.clone(), step: "walk".into(), ..note("The dog is gone", 9.0) };
    store.create("Town", &aside, Local::now()).unwrap();

    let results = || store.results("Town", Some(&name)).unwrap().text;
    let before = results();
    for (said, ms) in [("Slow by the boats", "21.5"), ("The dog is gone", "9")] {
        let after = before.split_once(&format!("\"{said}\"")).unwrap().1;
        let line = after.lines().nth(2).unwrap();
        assert_eq!(line, format!("  How fast the app ran: GPU {ms} ms."), "{before}");
    }
    // The first time isn't how it is now.
    assert_eq!(before.matches("How fast").count(), 2, "{before}");
    let now = Performance::of(&gpu(25.0));
    store.change("Town", &bench, |it| it.still_wrong[0].performance = now).unwrap();
    assert!(results().contains("How fast the app ran: GPU 25 ms.") && !results().contains("GPU 30"), "{}", results());
}

#[test]
fn each_note_of_a_step_has_its_own() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::new(folder.path().to_path_buf());
    let name = store.add_plan("Town", "- Walk", Local::now()).unwrap().name;
    for (text, ms) in [("Slow by the boats", 21.5), ("Slow at the inn", 30.0)] {
        let note = Note { text: text.into(), place: gpu(ms), ..Note::default() };
        store.note_at("Town", &name, "walk", &note, Local::now()).unwrap();
    }
    store.wrong_as_noted("Town", &name, "walk").unwrap();
    let results = store.results("Town", Some(&name)).unwrap().text;
    let lines: Vec<_> = results.lines().skip_while(|line| !line.contains("boats")).collect();
    assert_eq!((lines[0], lines[3]), ("  \"Slow by the boats\"", "  \"Slow at the inn\""), "{results}");
    assert_eq!(lines[2], "  How fast the app ran: GPU 21.5 ms.", "{results}");
    assert_eq!(lines[5], "  How fast the app ran: GPU 30 ms.", "{results}");
}
