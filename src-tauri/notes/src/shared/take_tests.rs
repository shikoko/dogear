use std::time::Duration;

use chrono::DateTime;

use super::*;
use crate::note::Added;
use crate::plan_answers::Verdict;

struct Here {
    folder: tempfile::TempDir,
    store: Store,
}

const ID: &str = "2026-12-24 184210 the-door";
const NOTE: Place = Place::Note(ID);
const PLAN: Place = Place::Plan("lamps");
const LAMPS: &str = "# Lamps\nBranch: lamps\n\n- [ ] One\n- [ ] Two\n";

impl Here {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().join("notes"));
        fs::create_dir_all(store.root()).unwrap();
        Self { folder, store }
    }

    fn take(&self, place: Place, before: Option<&str>, there: &str) {
        self.store.take_words("Town", place, before, there, SystemTime::now()).unwrap();
    }

    fn words(&self, place: Place) -> Option<String> {
        words(&self.store.place("Town", place)).unwrap()
    }

    /// Deletes for good, so that a test puts nothing in the Recycle Bin.
    fn lose(&self, place: Place, before: Option<&str>) -> bool {
        let delete = |path: &Path| {
            let deleted = if path.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) };
            Ok(deleted?)
        };
        self.store.lose_with("Town", place, before, delete).unwrap()
    }

    fn note(&self) -> Note {
        self.store.one("Town", ID).unwrap().note
    }

    fn file(&self, words: &str) -> PathBuf {
        let file = self.folder.path().join("came");
        fs::write(&file, words).unwrap();
        file
    }
}

fn note(note: &Note) -> String {
    serde_json::to_string(note).unwrap()
}

fn saying(text: &str) -> Note {
    Note { text: text.into(), ..Note::default() }
}

#[test]
fn a_note_comes_as_it_is_there_with_a_page_of_its_own() {
    let here = Here::new();
    let first = note(&saying("The door is stuck"));
    here.take(NOTE, None, &first);
    assert_eq!(here.words(NOTE).as_deref(), Some(first.as_str()), "the same to the letter, so it isn't sent back");
    let page = here.store.place("Town", NOTE).with_file_name("note.md");
    assert!(fs::read_to_string(&page).unwrap().contains("The door is stuck"));
    let second = note(&Note { added: vec![Added { text: "At night".into(), ..Added::default() }], ..saying("Stuck") });
    here.take(NOTE, Some(&first), &second);
    assert!(fs::read_to_string(page).unwrap().contains("At night"));
}

#[test]
fn what_you_added_meanwhile_stays() {
    let here = Here::new();
    let first = note(&saying("The door is stuck"));
    here.take(NOTE, None, &first);
    here.store.add("Town", ID, "From here", Local::now()).unwrap();
    here.take(NOTE, Some(&first), &note(&Note { status: Status::Claude, ..saying("The door is stuck") }));
    assert_eq!((here.note().status, here.note().added.len()), (Status::Claude, 1));
}

#[test]
fn something_that_isnt_a_note_changes_nothing() {
    let here = Here::new();
    here.take(NOTE, None, &note(&saying("The door is stuck")));
    for wrong in ["", "{", "[]", r#"{"status":"gone"}"#] {
        assert!(here.store.take_words("Town", NOTE, None, wrong, SystemTime::now()).is_err(), "{wrong}");
    }
    assert_eq!(here.note().text, "The door is stuck");
}

#[test]
fn a_plan_is_as_old_as_it_is_there_and_both_changes_stay() {
    let here = Here::new();
    let yesterday = SystemTime::now() - Duration::from_secs(24 * 60 * 60);
    here.store.take_words("Town", PLAN, None, LAMPS, yesterday).unwrap();
    let plan = here.store.plan("Town", "lamps").unwrap();
    assert_eq!(DateTime::parse_from_rfc3339(&plan.at).unwrap(), DateTime::<Local>::from(yesterday));
    let file = here.store.place("Town", PLAN);
    fs::write(&file, LAMPS.replace("One", "1")).unwrap();
    here.take(PLAN, Some(LAMPS), &LAMPS.replace("Two", "2"));
    assert_eq!(here.words(PLAN).unwrap(), LAMPS.replace("One", "1").replace("Two", "2"));
}

#[test]
fn answers_from_both_sides_are_the_plans() {
    let here = Here::new();
    here.take(PLAN, None, LAMPS);
    here.store.answer_step("Town", "lamps", "one", Some((Verdict::Done, "")), true).unwrap();
    here.take(Place::Answers("lamps"), None, r#"{"on":"","steps":{"two":{"verdict":"wrong","text":"Dark"}}}"#);
    let plan = here.store.plan("Town", "lamps").unwrap();
    assert_eq!((plan.answers["one"].verdict, plan.answers["two"].text.as_str()), (Verdict::Done, "Dark"));
}

#[test]
fn what_was_said_before_a_plan_changed_gets_another_number() {
    let here = Here::new();
    here.take(Place::Earlier("lamps", 1), None, "Here");
    here.take(Place::Earlier("lamps", 1), None, "There");
    let words = [1, 2].map(|number| here.words(Place::Earlier("lamps", number)).unwrap());
    assert_eq!(words, ["There", "Here"]);
}

#[test]
fn a_deleted_note_goes_unless_you_changed_it() {
    let here = Here::new();
    let first = note(&saying("The door is stuck"));
    here.take(NOTE, None, &first);
    here.store.add("Town", ID, "From here", Local::now()).unwrap();
    assert!(!here.lose(NOTE, Some(&first)));
    let changed = here.words(NOTE).unwrap();
    assert!(here.lose(NOTE, Some(&changed)) && here.store.list().is_empty());
    assert!(here.lose(NOTE, Some(&changed)), "it's gone already");
}

#[test]
fn a_fixed_note_that_goes_still_answers_its_step() {
    let here = Here::new();
    here.take(NOTE, None, &note(&Note { status: Status::Check, at: Local::now().to_rfc3339(), ..saying("Stuck") }));
    here.take(PLAN, None, &format!("# Doors\n\n- [ ] It opens [note: {ID}]\n"));
    here.store.close("Town", ID).unwrap();
    let fixed = here.words(NOTE).unwrap();
    assert!(here.lose(NOTE, Some(&fixed)));
    assert_eq!(here.store.plan("Town", "lamps").unwrap().answers.len(), 1);
    assert_eq!(here.store.fixed().unwrap().len(), 1);
}

#[test]
fn a_deleted_plan_takes_everything_of_it_along() {
    let here = Here::new();
    here.take(PLAN, None, LAMPS);
    here.take(Place::Answers("lamps"), None, "{}");
    here.take(Place::Earlier("lamps", 1), None, "Before");
    here.take(Place::Runs("lamps"), None, r#"{"count":0,"runs":[]}"#);
    assert!(here.lose(PLAN, Some(LAMPS)));
    let left = fs::read_dir(here.store.root().join("Town/plans")).unwrap().flatten().count();
    assert_eq!((left, here.store.plans().len()), (0, 0));
    assert!(here.lose(Place::Answers("lamps"), None));
}

#[test]
fn a_file_stays_while_the_note_has_it() {
    let here = Here::new();
    let place = Place::NoteFile(ID, "picture.png");
    let is_there = || here.store.place("Town", place).is_file();
    here.store.take_file("Town", place, &here.file("a picture"), false).unwrap();
    assert!(is_there() && here.store.list().is_empty(), "its words come after it");
    here.take(NOTE, None, &note(&Note { picture: "picture.png".into(), ..saying("The door is stuck") }));
    assert!(here.lose(place, None) && is_there());
    here.take(NOTE, here.words(NOTE).as_deref(), &note(&saying("The door is stuck")));
    assert!(!is_there(), "it isn't anyone's now");
    assert!(here.lose(place, None));
}

#[test]
fn only_files_of_the_note_go_with_their_name() {
    let here = Here::new();
    let other = here.store.place("Town", NOTE).with_file_name("../plan.txt");
    here.take(NOTE, None, &note(&Note { log: "../plan.txt".into(), ..saying("The door is stuck") }));
    fs::write(&other, "Something else").unwrap();
    here.take(NOTE, here.words(NOTE).as_deref(), &note(&saying("The door is stuck")));
    assert!(other.is_file());
}

#[test]
fn a_film_that_came_from_both_sides_is_there_twice() {
    let here = Here::new();
    let (film, file) = (Place::Film("dog"), Place::FilmFile("dog", "1.mp4"));
    let words = |look: &str| format!(r#"{{"title":"A dog","versions":[{{"file":"1.mp4","look":"{look}"}}]}}"#);
    here.store.take_file("Town", file, &here.file("here"), false).unwrap();
    here.take(film, None, &words("here"));
    here.store.take_file("Town", file, &here.file("there"), true).unwrap();
    here.take(film, None, &words("there"));
    let films = ["dog", "dog 2"].map(|name| {
        let film = here.store.film("Town", name).unwrap();
        (fs::read_to_string(film.folder.join("1.mp4")).unwrap(), film.film.versions[0].look.clone())
    });
    assert_eq!(films, ["there", "here"].map(|side| (side.to_string(), side.to_string())));
}
