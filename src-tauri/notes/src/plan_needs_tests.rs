use chrono::Local;
use serde_json::json;

use super::*;
use crate::plan_answers::Verdict;

const PLAN: &str = "# Rain\nBranch: rain\nVersion: 1\n## Build\n- Build [id: build]\n  Run: npm run build\n  Ask: Did it work?\n\
                    - If no: Stop: Tell me what it says [id: broken]\n- Look up [id: up]\n- Stop: Tell me [id: stop]\n- Look down [id: down]\n";

struct Town {
    _folder: tempfile::TempDir,
    store: Store,
    known: Known,
}

impl Town {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        store.add_plan("Town", PLAN, Local::now()).unwrap();
        Self { _folder: folder, store, known: Known::new() }
    }

    fn plan(&self) -> ListedPlan {
        self.store.plan("Town", "rain").unwrap()
    }

    fn answer(&self, key: &str, text: &str) {
        self.store.answer_step("Town", "rain", key, Some((Verdict::Done, text)), true).unwrap();
    }

    fn run(&self, state: State) {
        let run = Run { step: "build".into(), command: "npm run build".into(), ..Run::default() };
        let (run, _) = self.store.start_run("Town", "rain", run).unwrap();
        self.store.end_run("Town", "rain", &Run { state, ..run }).unwrap();
    }

    /// What an AI that waits hears now. It knows it from then on.
    fn hears(&mut self) -> String {
        let plan = self.plan();
        let words = self.store.needs(&plan, &self.known).join("\n");
        if !words.is_empty() {
            self.known = self.store.known_now(&plan);
        }
        words
    }

    fn change(&self, action: &str, id: &str, after: &str, step: &str) {
        let change = json!({ "action": action, "id": id, "after": after, "step": step });
        let change = serde_json::from_value(change).unwrap();
        self.store.change_plan("Town", "rain", &[change], true).unwrap();
    }
}

#[test]
fn a_stop_is_heard_once_and_only_when_you_come_to_it() {
    let mut town = Town::new();
    assert_eq!(town.hears(), "");
    // Looking at a stop that's further on isn't being there.
    town.store.go_to_step("Town", "rain", "stop").unwrap();
    assert_eq!(town.hears(), "");
    town.answer("build", "Yes");
    assert_eq!(town.hears(), "");
    town.answer("up", "");
    assert_eq!(town.hears(), "They're at a stop: \"Tell me\"");
    assert_eq!(town.hears(), "");
    // Looking back and coming here again is nothing new.
    town.store.go_to_step("Town", "rain", "up").unwrap();
    town.store.go_to_step("Town", "rain", "stop").unwrap();
    assert_eq!(town.hears(), "");
    town.answer("stop", "");
    assert_eq!(town.hears(), "");
    town.answer("down", "");
    assert_eq!(town.hears(), "They've finished the plan.");
    assert_eq!(town.hears(), "");
}

#[test]
fn the_same_stop_counts_again_after_something_new_before_it() {
    let mut town = Town::new();
    town.answer("build", "Yes");
    town.answer("up", "");
    assert!(!town.hears().is_empty());
    town.change("replace", "up", "", "- Look up there");
    assert_eq!(town.hears(), "", "other words aren't an answer");
    town.change("add", "", "up", "- Look left [id: left]");
    assert_eq!(town.hears(), "");
    town.answer("left", "");
    town.store.go_to_step("Town", "rain", "stop").unwrap();
    assert_eq!(town.hears(), "They're at a stop: \"Tell me\"");
}

#[test]
fn an_answer_that_leads_to_a_stop_is_said_with_it() {
    let mut town = Town::new();
    town.answer("build", "No");
    let words = "They're at a stop: \"Tell me what it says\"\nThey answered \"Did it work?\" with No, at \"Build\".";
    assert_eq!(town.hears(), words);
}

#[test]
fn every_failed_command_is_heard_unless_its_step_is_done() {
    let mut town = Town::new();
    town.run(State::Worked);
    assert_eq!(town.hears(), "");
    town.run(State::Failed);
    let words = town.hears();
    assert!(words.starts_with("A command failed at \"Build\".\n`npm run build` failed"), "{words}");
    assert_eq!(town.hears(), "");
    town.run(State::Failed);
    assert!(!town.hears().is_empty(), "it failed again");
    town.run(State::Failed);
    town.answer("build", "Yes");
    assert_eq!(town.hears(), "");
}

#[test]
fn ending_a_plan_yourself_is_heard_and_so_is_whats_wrong_at_the_end() {
    let mut town = Town::new();
    town.answer("build", "Yes");
    town.store.end_plan("Town", "rain", true).unwrap();
    assert!(town.plan().is_over());
    assert_eq!(town.hears(), "They ended the plan themselves.");
    town.store.end_plan("Town", "rain", false).unwrap();
    assert_eq!(town.hears(), "");
    town.answer("up", "");
    town.answer("stop", "");
    town.store.answer_step("Town", "rain", "down", Some((Verdict::Wrong, "Too dark")), true).unwrap();
    assert_eq!(town.hears(), "They've finished the plan. Something was wrong at 1 step.");
}
