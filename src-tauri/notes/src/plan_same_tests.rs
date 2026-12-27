use chrono::{DateTime, Local, TimeZone};

use super::*;
use crate::plan_answers::Verdict;

struct Town {
    store: Store,
    _folder: tempfile::TempDir,
}

impl Town {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        Self { store: Store::new(folder.path().to_path_buf()), _folder: folder }
    }

    /// Sends a plan on the round's branch, and gives its name.
    fn send(&self, head: &str, steps: &[&str]) -> String {
        let steps: Vec<_> = steps.iter().map(|step| format!("- {step}\n")).collect();
        let text = format!("{head}\nBranch: feature/big-build\n\n{}", steps.concat());
        self.store.add_plan("Town", &text, now()).unwrap().name
    }

    fn answer(&self, name: &str, key: &str) {
        self.store.answer_step("Town", name, key, Some((Verdict::Done, "")), true).unwrap();
    }

    fn answers(&self, name: &str) -> usize {
        self.store.plan("Town", name).unwrap().answers.len()
    }
}

fn now() -> DateTime<Local> {
    Local.with_ymd_and_hms(2026, 12, 27, 0, 15, 30).unwrap()
}

#[test]
fn the_plans_of_a_round_stay_beside_each_other_on_one_branch() {
    let town = Town::new();
    let sea = town.send("# The sea at night\nRound: The big build\nOrder: 1", &["Build [id: build]", "The boats"]);
    let well = town.send("# The well\nRound: The big build\nOrder: 2", &["Build [id: build]", "The bucket"]);
    assert_ne!(sea, well);
    town.answer(&sea, "the boats");
    // The same one again, with other steps and another place, and the round's name in other letters.
    let again =
        town.send("# The Sea at Night\nRound: the big  build\nOrder: 3", &["The boats", "The fish", "The moon"]);
    assert_eq!((again.as_str(), town.answers(&again)), (sea.as_str(), 1));
    // Another title, at the same place, with most of the same steps.
    let renamed =
        town.send("# The old well\nRound: The big build\nOrder: 2", &["Build [id: build]", "The bucket", "A cat"]);
    assert_eq!(renamed, well);
    // Another one that has the same place by mistake.
    let other = town.send("# The baker\nRound: The big build\nOrder: 2", &["Build [id: build]", "The bread"]);
    assert!(other != well && town.store.plans().len() == 3);
    // The same title in another round is other work.
    let next = town.send("# The baker\nRound: The next build\nOrder: 2", &["Build [id: build]", "The bread"]);
    assert!(next != other && town.store.plans().len() == 4);
}

#[test]
fn a_long_plan_isnt_lost_to_the_first_one_of_a_round() {
    let town = Town::new();
    let long = town.send("# Everything", &["Build", "The boats", "The well", "The baker", "The cats"]);
    town.answer(&long, "build");
    let first = town.send("# The sea\nRound: The big build\nOrder: 1", &["Build", "The boats"]);
    assert_ne!(first, long);
    // And a plan that forgets its round doesn't take the place of one in it.
    assert_ne!(town.send("# The well", &["The well", "The bucket"]), first);
}

#[test]
fn a_plan_that_was_a_part_can_go_into_a_round_with_its_answers() {
    let town = Town::new();
    let second = town.send("# The harbour, part 2 of 5", &["Build", "The boats", "The fish"]);
    let third = town.send("# The well, part 3 of 5", &["Build", "The bucket", "The water"]);
    town.answer(&second, "build");
    let sent = town.send("# The harbour\nRound: The big build\nOrder: 2", &["Build", "The boats", "The fish"]);
    assert_eq!((sent.as_str(), town.answers(&sent)), (second.as_str(), 1));
    // You answered a step that this one doesn't have.
    town.answer(&third, "the water");
    let sent = town.send("# The well\nRound: The big build\nOrder: 3", &["Build", "The bucket"]);
    assert_ne!(sent, third);
    // The agent left the round out, and it's still the same plan.
    let sent = town.send("# The harbour", &["Build", "The boats", "The fish", "The moon"]);
    assert_eq!((sent.as_str(), town.answers(&sent)), (second.as_str(), 1));
}
