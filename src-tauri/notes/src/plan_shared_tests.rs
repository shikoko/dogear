//! A step that checks several notes, as you go through it.

use chrono::Local;

use super::*;
use crate::note::{Note, Status};
use crate::plan_answers::Verdict;
use crate::plan_results::Results;
use crate::plan_said::Wrong;
use crate::store::Store;

struct Town {
    _folder: tempfile::TempDir,
    store: Store,
    /// The notes that the second step checks.
    notes: [String; 3],
}

impl Town {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        let notes = ["The bench", "The lamp", "The dog"].map(|text| {
            let note = Note { text: text.into(), ..Note::default() };
            let id = store.create("Town", &note, Local::now()).unwrap().id;
            store.change("Town", &id, |note| (note.status, note.fix) = (Status::Check, "Moved".into())).unwrap();
            id
        });
        let steps =
            format!("- Pull\n- Walk [note: {}] [id: walk]\n  Run: npm start\n- Stop: Tell me", notes.join(", "));
        store.add_plan("Town", &format!("# Rain\nBranch: rain\n## Town\n{steps}\n"), Local::now()).unwrap();
        Self { _folder: folder, store, notes }
    }

    fn plan(&self) -> ListedPlan {
        self.store.plan("Town", "rain").unwrap()
    }

    fn key(&self, at: usize) -> String {
        format!("walk [{}]", self.notes[at])
    }

    fn wrong(&self, at: usize, text: &str) -> Wrong {
        let note = Note { text: text.into(), ..Note::default() };
        self.store.wrong_at("Town", "rain", &self.key(at), &note, Local::now()).unwrap()
    }

    /// Ticks the step for these notes.
    fn tick(&self, notes: &[usize], answer: Option<(Verdict, &str)>, go_on: bool) {
        let keys: Vec<_> = notes.iter().map(|at| self.key(*at)).collect();
        self.store.answer_steps("Town", "rain", &keys, answer, go_on).unwrap();
    }

    fn status(&self) -> [Status; 3] {
        self.notes.each_ref().map(|id| self.store.one("Town", id).unwrap().note.status)
    }

    fn results(&self) -> Results {
        self.store.results("Town", Some("rain")).unwrap()
    }
}

const DONE: Option<(Verdict, &str)> = Some((Verdict::Done, ""));

#[test]
fn it_counts_once() {
    let town = Town::new();
    let plan = town.plan();
    assert_eq!((plan.plan.steps().count(), plan.plan.count(), plan.left()), (5, 3, 3));
    let places = ["pull", &town.key(0), &town.key(2), "tell me"].map(|key| plan.place(key));
    assert_eq!(places, ["Step 1 of 3", "Step 2 of 3", "Step 2 of 3", "Step 3 of 3"]);
    assert_eq!(plan.place_of_note(&town.key(2)), "Step 2 of 3, note 3 of 3");
    assert_eq!(plan.place_of_note("pull"), "Step 1 of 3");
    assert!(town.results().text.contains("Town: not yet (3 steps)."));
}

#[test]
fn one_note_can_be_still_wrong_and_the_rest_fixed() {
    let town = Town::new();
    town.store.answer_step("Town", "rain", "pull", DONE, true).unwrap();
    assert_eq!(town.plan().on, town.key(0));
    // You're still at the step, at its next note, until each has an answer.
    assert!(matches!(town.wrong(1, "It's dark"), Wrong::SentBack(id) if id == town.notes[1]));
    assert_eq!((town.plan().on, town.plan().left()), (town.key(2), 2));
    town.tick(&[0, 2], DONE, true);
    let plan = town.plan();
    assert_eq!((plan.on.as_str(), plan.left()), ("tell me", 1));
    assert_eq!(town.status(), [Status::Fixed, Status::Claude, Status::Fixed]);
    let text = town.results().text;
    for (at, words) in [(0, "Done: Walk"), (1, "Wrong: Walk"), (2, "Done: Walk")] {
        assert!(text.contains(&format!("- {words} [note: {}]", town.notes[at])), "{text}");
    }

    // The tick was for both, and it's taken back for both.
    town.tick(&[0, 2], None, false);
    assert_eq!(town.status(), [Status::Check, Status::Claude, Status::Check]);
    assert_eq!(town.plan().left(), 2);
}

#[test]
fn it_goes_back_to_a_note_you_left_out() {
    let town = Town::new();
    town.wrong(2, "It's gone");
    assert_eq!(town.plan().on, town.key(0));
    town.wrong(0, "It's there");
    assert_eq!(town.plan().on, town.key(1));
    town.tick(&[1], DONE, true);
    assert_eq!(town.plan().on, "tell me");
}

#[test]
fn only_the_note_with_a_new_fix_opens_again() {
    let town = Town::new();
    town.wrong(1, "It's dark");
    town.tick(&[0, 2], DONE, true);
    assert_eq!(town.plan().left(), 2);
    let fixed = |note: &mut Note| (note.status, note.fix) = (Status::Check, "Brighter".into());
    town.store.change("Town", &town.notes[1], fixed).unwrap();
    let plan = town.plan();
    assert_eq!((plan.left(), plan.answers.len(), plan.before.len()), (3, 2, 1));
    assert_eq!(plan.next(""), "pull");
    assert_eq!(plan.next("pull"), town.key(1));
}

#[test]
fn a_command_ran_for_all_of_its_notes() {
    use crate::runs::{Run, State, run_of};
    let town = Town::new();
    let run = Run { step: town.key(1), command: "npm start".into(), ..Run::default() };
    let (run, _) = town.store.start_run("Town", "rain", run).unwrap();
    town.store.end_run("Town", "rain", &Run { state: State::Failed, ..run }).unwrap();
    let (plan, runs) = (town.plan(), town.store.runs("Town", "rain"));
    let ran = plan.plan.steps().filter(|step| run_of(&runs, step, "npm start").is_some()).count();
    assert_eq!(ran, 3);
    // And you and your agent hear of it once.
    assert_eq!(town.results().text.matches("`npm start` failed").count(), 1);
    assert_eq!(town.store.needs(&plan, &Default::default()).len(), 1);
}
