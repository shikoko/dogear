//! What an AI hears about a project that several people work on.

use super::*;
use crate::plan_said::Wrong;
use crate::who::{Lock, OWNER, Who};

const ANA: u32 = 2;
const PLAN: &str =
    "# Lamps\n## At home\n- Look at the lamp\n- Ask: Is it warm?\n- The door opens\n## Outside\n- Rain\n";

impl Agent {
    /// From here on it's this one's PC, with the same files.
    fn on_the_pc_of(&self, me: u32, locks: Vec<Lock>) {
        let names = [(OWNER, "Bogdan".to_string()), (ANA, "Ana".into())].into();
        self.store.keep_who("Town", Who { me, names, locks, ..Who::default() }).unwrap();
    }

    fn says(&self, step: &str, verdict: Verdict, text: &str) {
        let plan = &self.store.plans()[0];
        let step =
            plan.plan.steps().find(|it| it.in_words(" ").contains(step)).unwrap_or_else(|| panic!("{:#?}", plan.plan));
        self.store.answer_step("Town", &plan.name, &step.key, Some((verdict, text)), true).unwrap();
    }

    fn hears(&self, tool: &str, with: Value) -> String {
        let (went, words) = self.call(tool, with);
        assert!(went, "{words}");
        words
    }
}

fn has(words: &str, all: &[&str]) {
    for one in all {
        assert!(words.contains(one), "There's no {one:?} in:\n{words}");
    }
}

#[test]
fn everything_about_a_note_has_a_name() {
    let mut agent = Agent::new();
    // From before it was shared, so it's the owner's.
    let first = agent.note("Town", "The lamp is dark", 0.0);
    agent.on_the_pc_of(ANA, Vec::new());
    let second = agent.note("Town", "The bench blocks the door", 0.0);
    let id = |name: &str| name.split_once('/').unwrap().1.to_string();
    agent.store.add("Town", &id(&first), "Only at night", Local::now()).unwrap();
    agent.on_the_pc_of(OWNER, Vec::new());
    agent.store.same_here("Town", &id(&second), true, Local::now()).unwrap();
    agent.store.same_here("Town", &id(&second), true, Local::now()).unwrap();

    let list = agent.hears("list_notes", json!({}));
    has(&list, &["new, made by Ana, Bogdan saw the same, no labels yet", "new, made by Bogdan, no labels yet"]);
    has(&agent.hears("read_note", json!({ "note": first })), &["- **Made by:** Bogdan\n", "Ana added this later, at "]);
    has(&agent.hears("read_note", json!({ "note": second })), &["- **Made by:** Ana\n- **Saw the same:** Bogdan\n"]);

    agent.store.same_here("Town", &id(&second), false, Local::now()).unwrap();
    assert!(!agent.hears("read_note", json!({ "note": second })).contains("Saw the same"));
    agent.store.change("Town", &id(&second), |note| note.status = crate::note::Status::Check).unwrap();
    agent.on_the_pc_of(ANA, Vec::new());
    agent.store.send_back("Town", &id(&second), "Now it's in the wall").unwrap();
    has(&agent.hears("read_note", json!({ "note": second })), &["What Ana said about it:\n\n> Now it's in the wall"]);
}

#[test]
fn how_a_plan_went_says_who_tested_what() {
    let agent = Agent::new();
    agent.store.add_plan("Town", PLAN, Local::now()).unwrap();
    let name = agent.store.plans()[0].name.clone();
    let results = || agent.hears("read_results", json!({ "project": "Town" }));
    agent.on_the_pc_of(ANA, Vec::new());
    agent.says("Is it warm?", Verdict::Done, "A bit");
    let note = Note { text: "Too dark".into(), ..Note::default() };
    let made = agent.store.wrong_at("Town", &name, "look at the lamp", &note, Local::now()).unwrap();
    assert!(matches!(made, Wrong::New(made) if made.note.by == ANA));
    // For whoever said it all, it's as it always was.
    let own = results();
    has(&own, &["- Wrong: Look at the lamp", "My answer: A bit"]);
    assert!(!own.contains("Tested by"));

    let lock = Lock { plan: name.clone(), person: ANA, since: 1, last: 2 };
    agent.on_the_pc_of(OWNER, vec![lock]);
    let hers = results();
    has(&hers, &["\nTested by Ana (last answer 20", "\nAna is on this plan now.\n", "Ana's answer: A bit"]);
    has(&hers, &["- Wrong, says Ana (I told you before): Look at the lamp"]);

    agent.on_the_pc_of(OWNER, Vec::new());
    std::thread::sleep(std::time::Duration::from_millis(5));
    agent.says("The door opens", Verdict::Done, "");
    agent.says("Is it warm?", Verdict::Done, "No");
    let warm = agent.store.plans()[0].answers.values().find(|it| it.text == "No").cloned().unwrap();
    assert_eq!((warm.by, warm.before.len(), warm.before[0].text.as_str()), (OWNER, 1, "A bit"), "hers stays under it");
    let both = results();
    has(&both, &["\nTested by Ana (last answer 20", ") and me (last answer 20", "- Done: The door opens"]);
    assert!(!both.contains("on this plan now"));
}

#[test]
fn a_note_that_was_closed_elsewhere_answers_its_step_for_whoever_closed_it() {
    let mut agent = Agent::new();
    let note = agent.note("Town", "The lamp is dark", 0.0);
    let id = note.split_once('/').unwrap().1;
    agent.store.add_plan("Town", &format!("# Lamps\n- Look at the lamp [note: {id}]\n- Rain\n"), Local::now()).unwrap();
    agent.store.change("Town", id, |note| note.status = crate::note::Status::Check).unwrap();
    agent.on_the_pc_of(ANA, Vec::new());
    agent.store.close("Town", id).unwrap();
    let plan = &agent.store.plans()[0];
    let answer = plan.answers.values().next().unwrap();
    assert_eq!((answer.verdict, answer.by, answer.at.is_empty()), (Verdict::Done, ANA, false));
    let moved: Vec<_> = agent.store.one("Town", id).unwrap().note.moved.iter().map(|it| it.by).collect();
    assert_eq!(moved, [0, ANA]);
}
