//! What you do on your iPhone, in the cloud copy and then on the PC.

use std::fs;

use super::*;
use crate::who::{Lock, Who};

/// The same project on the PC and in the cloud copy.
struct Both {
    folder: tempfile::TempDir,
    pc: Store,
    there: Store,
}

impl Both {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let (pc, there) = (Store::new(folder.path().join("pc")), Store::new(folder.path().join("cloud/notes")));
        fs::create_dir_all(folder.path().join("sent")).unwrap();
        Self { folder, pc, there }
    }

    /// A note that the AI says it has fixed, in both.
    fn to_check(&self) -> String {
        let note = Note {
            text: "The bench blocks the door".into(),
            status: Status::Check,
            fix: "Moved it".into(),
            fix_picture: "fix.png".into(),
            ..Note::default()
        };
        let id = self.pc.create("Town", &note, Local::now()).unwrap().id;
        assert_eq!(self.there.create_as("Town", &note, &id).unwrap().id, id);
        for store in [&self.pc, &self.there] {
            fs::write(store.folder("Town", &id).unwrap().join("fix.png"), "a picture").unwrap();
        }
        id
    }

    fn ask(&self, what: Value) -> (Value, Vec<Done>) {
        let mut asked = what;
        asked["project"] = "Town".into();
        let said = answer(self.there.root().to_path_buf(), serde_json::from_value(asked).unwrap()).unwrap();
        // As it's kept in between.
        let done = said.done.iter().map(|it| serde_json::from_value(serde_json::to_value(it).unwrap()).unwrap());
        (said.answer, done.collect())
    }

    /// Asks, and the PC does the same after that.
    fn both(&self, what: Value) -> Value {
        let (answer, done) = self.ask(what);
        assert_eq!(done.len(), usize::from(answer.get("problem").is_none()), "{answer}");
        self.catch_up(&done);
        answer
    }

    fn catch_up(&self, done: &[Done]) {
        for done in done {
            let _ = self.pc.catch_up(done, &self.folder.path().join("sent")).unwrap();
        }
    }

    fn notes(&self, id: &str) -> [Note; 2] {
        [&self.there, &self.pc].map(|store| store.one("Town", id).unwrap().note)
    }
}

fn problem(answer: &Value) -> &str {
    answer["problem"].as_str().unwrap_or_default()
}

#[test]
fn a_note_you_say_is_fixed_is_fixed_on_the_pc_too() {
    let both = Both::new();
    let id = both.to_check();
    // It says something else there by now.
    let other = both.ask(json!({ "what": "fixed", "id": id, "fix": "Something older" }));
    assert!(problem(&other.0).contains("changed since") && other.1.is_empty());
    both.both(json!({ "what": "fixed", "id": id, "fix": "Moved it" }));
    let [there, here] = both.notes(&id);
    assert_eq!((there.status, here.status), (Status::Fixed, Status::Fixed));
    // When you said so, and not when the PC heard of it.
    assert_eq!(there.fixed_at, here.fixed_at);
    let again = both.ask(json!({ "what": "fixed", "id": id, "fix": "Moved it" }));
    assert!(!problem(&again.0).is_empty());
}

#[test]
fn what_is_still_wrong_goes_back_to_the_ai() {
    let both = Both::new();
    let id = both.to_check();
    let empty = both.ask(json!({ "what": "still-wrong", "id": id, "fix": "Moved it", "text": " " }));
    assert_eq!(problem(&empty.0), "Type something first.");
    both.both(json!({ "what": "still-wrong", "id": id, "fix": "Moved it", "text": " It's in the flowers " }));
    for (note, store) in both.notes(&id).into_iter().zip([&both.there, &both.pc]) {
        let [again] = &note.still_wrong[..] else { panic!("{note:?}") };
        assert_eq!(
            (note.status, again.text.as_str(), again.fix.as_str()),
            (Status::Claude, "It's in the flowers", "Moved it")
        );
        assert_eq!(again.fix_picture, "fix-1.png");
        assert!(store.folder("Town", &id).unwrap().join("fix-1.png").is_file());
    }
}

#[test]
fn either_answer_can_be_taken_back() {
    let both = Both::new();
    let [fixed, wrong] = [both.to_check(), both.to_check()];
    both.both(json!({ "what": "fixed", "id": fixed, "fix": "Moved it" }));
    both.both(json!({ "what": "still-wrong", "id": wrong, "fix": "Moved it", "text": "No" }));
    for id in [&fixed, &wrong] {
        both.both(json!({ "what": "take-back", "id": id }));
        for note in both.notes(id) {
            assert_eq!((note.status, note.fix.as_str(), note.still_wrong.len()), (Status::Check, "Moved it", 0));
        }
    }
    let twice = both.ask(json!({ "what": "take-back", "id": wrong }));
    assert!(problem(&twice.0).contains("changed since"));
}

#[test]
fn an_answer_is_also_taken_back_if_the_pc_was_quick() {
    let both = Both::new();
    let id = both.to_check();
    both.both(json!({ "what": "fixed", "id": id, "fix": "Moved it" }));
    // The PC only copies what isn't fixed.
    fs::remove_dir_all(both.there.folder("Town", &id).unwrap()).unwrap();
    both.both(json!({ "what": "take-back", "id": id }));
    assert_eq!(both.pc.one("Town", &id).unwrap().note.status, Status::Check);
}

#[test]
fn nothing_you_typed_is_lost_if_the_note_changed_meanwhile() {
    let both = Both::new();
    let [wrong, fixed, gone] = [both.to_check(), both.to_check(), both.to_check()];
    let said = |id: &str, what: &str| json!({ "what": what, "id": id, "fix": "Moved it", "text": "Still there" });
    let done =
        [(&wrong, "still-wrong"), (&fixed, "fixed"), (&gone, "fixed")].map(|(id, what)| both.ask(said(id, what)).1);
    for id in [&wrong, &fixed] {
        both.pc.change("Town", id, |note| note.fix = "Moved it again".into()).unwrap();
    }
    fs::remove_dir_all(both.pc.folder("Town", &gone).unwrap()).unwrap();
    both.catch_up(&done.concat());
    let note = both.pc.one("Town", &wrong).unwrap().note;
    assert_eq!((note.status, note.added[0].text.as_str()), (Status::Check, "Still there"));
    // You haven't seen that fix.
    assert_eq!(both.pc.one("Town", &fixed).unwrap().note.status, Status::Check);
}

#[test]
fn a_new_note_has_the_same_name_on_the_pc_and_then_gets_its_picture() {
    let both = Both::new();
    // The phone is somewhere else than the PC.
    let at = Utc::now().with_timezone(&FixedOffset::east_opt(3 * 3600).unwrap());
    let made = both.both(json!({ "what": "note", "text": "The baker closes too late", "at": at.to_rfc3339() }));
    let id = made["id"].as_str().unwrap();
    assert_eq!(id, format!("{} the-baker-closes-too-late", at.format("%Y-%m-%d %H%M%S")));
    for note in both.notes(id) {
        assert_eq!((note.text.as_str(), note.status), ("The baker closes too late", Status::New));
        assert!(note.picture.is_empty() && note.problem == NO_PICTURE);
    }
    let folder = both.pc.folder("Town", id).unwrap();
    let page = || fs::read_to_string(folder.join("note.md")).unwrap();
    assert!(page().contains("on the person's iPhone") && !page().contains("- **Picture:**"), "{}", page());
    fs::write(both.folder.path().join("sent/fresh.jpg"), b"\xff\xd8\xff\xe0 a picture").unwrap();
    both.both(json!({ "what": "picture", "id": id, "sent": "fresh.jpg" }));
    for note in both.notes(id) {
        assert_eq!((note.picture.as_str(), note.problem.as_str()), ("picture.jpg", ""));
    }
    assert!(fs::read(folder.join("picture.jpg")).unwrap().ends_with(b"a picture"));
    assert!(page().contains("`picture.jpg`, chosen on the iPhone") && !page().contains("picture.png"), "{}", page());
    // It only ever gets one.
    let twice = both.ask(json!({ "what": "picture", "id": id, "sent": "fresh.jpg" }));
    assert!(problem(&twice.0).contains("already"));
}

#[test]
fn a_picture_that_never_came_leaves_the_words() {
    let both = Both::new();
    let made = both.both(json!({ "what": "note", "text": "Too dark", "at": Utc::now().to_rfc3339() }));
    let id = made["id"].as_str().unwrap();
    fs::write(both.folder.path().join("sent/not.jpg"), "not a picture").unwrap();
    for sent in ["gone.jpg", "not.jpg"] {
        let done = Done::Pictured { project: "Town".into(), id: id.into(), picture: sent.into() };
        both.catch_up(&[done]);
    }
    let note = both.pc.one("Town", id).unwrap().note;
    assert_eq!((note.text.as_str(), note.picture.as_str()), ("Too dark", ""));
}

#[test]
fn a_phone_with_a_wrong_clock_makes_a_note_of_now() {
    let both = Both::new();
    let (made, _) = both.ask(json!({ "what": "note", "text": "Dark", "at": "2031-01-01T10:00:00+01:00" }));
    assert!(made["id"].as_str().unwrap().starts_with(&Utc::now().format("%Y-").to_string()));
    let long = "a".repeat(LONGEST + 1);
    let (said, _) = both.ask(json!({ "what": "note", "text": long, "at": Utc::now().to_rfc3339() }));
    assert!(problem(&said).contains("too long"));
}

#[test]
fn it_sees_everything_but_what_is_fixed() {
    let both = Both::new();
    let (open, fixed) = (both.to_check(), both.to_check());
    both.both(json!({ "what": "fixed", "id": fixed, "fix": "Moved it" }));
    both.there.add_plan("Town", "# Rain\nBranch: rain\n- Look", Local::now()).unwrap();
    both.there.put_page("Town", "# Oil\nPage: oil\nKind: Things\n\nYou press it.", &[], Local::now()).unwrap();
    let (seen, done) = both.ask(json!({ "what": "look" }));
    assert!(done.is_empty());
    assert_eq!((seen["notes"][0]["id"].as_str(), seen["notes"].as_array().unwrap().len()), (Some(open.as_str()), 1));
    assert_eq!((seen["plans"][0]["title"].as_str(), seen["pages"][0]["title"].as_str()), (Some("Rain"), Some("Oil")));
    // Nobody said what you've read, so it doesn't say that all of it is new.
    assert_eq!(seen["pages"][0]["isNew"], false);
}

#[test]
fn a_page_you_open_isnt_new_on_the_pc_either() {
    let both = Both::new();
    for store in [&both.pc, &both.there] {
        for name in ["oil", "bread"] {
            let text = format!("# {name}\nPage: {name}\nKind: Things\n\nYou make it.");
            store.put_page("Town", &text, &[], Local::now()).unwrap();
        }
        store.open_page("Town", "bread").unwrap();
    }
    let is_new = |store: &Store| store.page("Town", "oil").unwrap().is_new;
    assert_eq!(both.ask(json!({ "what": "look" })).0["pages"][1]["isNew"], true);
    both.both(json!({ "what": "page", "name": "oil" }));
    assert!(!is_new(&both.there) && !is_new(&both.pc));
    // It's no news the second time.
    assert!(both.ask(json!({ "what": "page", "name": "oil" })).1.is_empty());
}

#[test]
fn a_note_waits_for_whoever_tests_it() {
    let both = Both::new();
    let id = both.to_check();
    both.there.add_plan("Town", &format!("# The sea\nBranch: sea\n- Look [note: {id}]"), Local::now()).unwrap();
    let names = [(1, "Bogdan".to_string()), (2, "Ana".into())].into();
    let locks = vec![Lock { plan: "sea".into(), person: 2, since: 1, last: 2 }];
    both.there.keep_who("Town", Who { me: 1, names, locks, ..Who::default() }).unwrap();
    let (said, done) = both.ask(json!({ "what": "fixed", "id": id, "fix": "Moved it" }));
    assert_eq!((problem(&said), done.len()), ("Ana is testing this, in \"The sea\".", 0));
}
