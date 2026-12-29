use std::time::Duration;

use chrono::Local;

use super::*;
use crate::plan_answers::Verdict;

struct Town {
    store: Store,
    _folder: tempfile::TempDir,
}

const ME: u32 = 2;

impl Town {
    /// A round of four plans, with a step in each.
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        for number in 1..5 {
            let plan = format!("# Plan {number}\nBranch: {number}\nRound: The big build\nOrder: {number}\n- One");
            assert_eq!(store.add_plan("Town", &plan, Local::now()).unwrap().name, number.to_string());
        }
        Self { store, _folder: folder }
    }

    /// The plans, each with who is on it. True if that's news.
    fn on(&self, locks: &[(&str, u32)]) -> bool {
        let lock = |&(plan, person): &(&str, u32)| Lock { plan: plan.into(), person, since: 1, last: 2 };
        let names = [(1, "Bogdan".to_string()), (ME, "Ana".into()), (3, "Tom".into())].into();
        let who = Who { me: ME, names, locks: locks.iter().map(lock).collect(), lost: Vec::new() };
        self.store.keep_who("Town", who).unwrap()
    }

    fn live(&self) -> String {
        self.store.live_plan(Some("Town")).map(|plan| plan.name).unwrap_or_default()
    }

    fn free(&self) -> String {
        self.store.free_plan(Some("Town")).map(|plan| plan.name).unwrap_or_default()
    }

    fn do_it(&self, plan: &str) {
        // Which one was done last is known by the time.
        std::thread::sleep(Duration::from_millis(5));
        self.store.answer_step("Town", plan, "one", Some((Verdict::Done, "")), true).unwrap();
    }
}

#[test]
fn a_plan_says_who_is_on_it() {
    let town = Town::new();
    let plan = |name: &str| town.store.plan("Town", name).unwrap();
    assert!(!plan("1").shared && plan("1").held.is_none());
    assert!(town.on(&[("1", 1), ("2", ME)]) && !town.on(&[("1", 1), ("2", ME)]));
    let held = Held { number: 1, name: "Bogdan".into(), mine: false, since: 1, last: 2, lost: false };
    assert_eq!((plan("1").held.clone(), plan("1").is_taken(), plan("1").is_mine()), (Some(held), true, false));
    assert!(plan("2").is_mine() && !plan("2").is_taken() && plan("2").shared);
    assert!(plan("3").held.is_none() && plan("3").shared);
    // What's finished can be read like any other.
    town.do_it("1");
    assert!(!plan("1").is_taken());
}

#[test]
fn you_go_on_with_your_own_plan_and_never_with_somebody_elses() {
    let town = Town::new();
    town.on(&[("1", 1), ("2", 3)]);
    assert_eq!((town.live(), town.free()), ("3".into(), "3".into()));
    // You've started the last one, and then somebody else did something.
    town.on(&[("1", 1), ("2", 3), ("4", ME)]);
    town.do_it("1");
    assert_eq!(town.live(), "4");
    // Yours is finished, and nobody has told the AI yet.
    town.do_it("4");
    assert_eq!(town.live(), "4");
    town.on(&[("2", 3)]);
    assert_eq!(town.free(), "4");
    town.store.told_results("Town", "4", &[]).unwrap();
    assert_eq!(town.free(), "1");
    town.store.told_results("Town", "1", &[]).unwrap();
    assert_eq!(town.free(), "3");
}

#[test]
fn a_taken_plan_only_shows_if_theres_no_other() {
    let town = Town::new();
    town.on(&[("1", 1), ("2", 3), ("3", 1), ("4", 3)]);
    assert_eq!((town.live(), town.free()), ("1".into(), String::new()));
    assert!(town.store.testing("Town").is_none(), "a note isn't about a plan that somebody else is on");
    town.on(&[("1", 1), ("2", ME)]);
    assert_eq!(town.store.testing("Town").map(|(plan, _)| plan.name), Some("2".into()));
}

#[test]
fn you_hear_that_somebody_took_over_until_you_start_another() {
    let town = Town::new();
    let is_lost = |plan: &str| town.store.plan("Town", plan).unwrap().held.is_some_and(|held| held.lost);
    town.on(&[("2", ME)]);
    town.on(&[("2", 3)]);
    assert!(is_lost("2") && town.live() == "2" && town.free() == "1");
    town.on(&[("2", 3), ("4", 1)]);
    assert!(is_lost("2") && !is_lost("4"));
    town.store.lost_seen("Town").unwrap();
    assert!(!is_lost("2") && town.live() == "1");

    town.on(&[("2", ME)]);
    town.on(&[("2", 3)]);
    town.on(&[("2", 3), ("3", ME)]);
    assert!(!is_lost("2") && town.live() == "3");
    // Handed back, it's nobody's.
    town.on(&[]);
    assert!(!is_lost("3") && town.live() == "1");
}
