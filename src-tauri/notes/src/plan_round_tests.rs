use super::*;
use crate::plan_answers::Verdict;
use crate::plan_change::Action;

struct Town {
    _folder: tempfile::TempDir,
    store: Store,
}

impl Town {
    /// Three plans of a round, `one` to `three`, and one that's in another round.
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let town = Self { store: Store::new(folder.path().to_path_buf()), _folder: folder };
        for (order, title) in [(1, "One"), (2, "Two"), (3, "Three")] {
            town.add(title, "The big build", order);
        }
        town.add("Four", "The small build", 3);
        town
    }

    fn add(&self, title: &str, round: &str, order: u32) {
        let name = title.to_lowercase();
        let text = format!(
            "# {title}\nBranch: {name}\nVersion: 1.0\nRound: {round}\nOrder: {order}\n\nIt's new.\n\n- Look at {name} [id: \
             look]\n- Is it nice? [id: nice]\n"
        );
        assert_eq!(self.store.add_plan("Town", &text, Local::now()).unwrap().name, name);
    }

    fn change(&self, except: &[&str], changes: &[Change]) -> std::result::Result<RoundAfter, String> {
        let except: Vec<_> = except.iter().map(|name| (*name).to_string()).collect();
        self.store.change_round("Town", "the big  BUILD", &except, changes).map_err(|problem| problem.to_string())
    }

    fn plan(&self, name: &str) -> ListedPlan {
        self.store.plan("Town", name).unwrap()
    }

    fn texts(&self) -> Vec<(String, String)> {
        let text = |plan: &ListedPlan| (plan.name.clone(), fs::read_to_string(&plan.file).unwrap());
        let mut all: Vec<_> = self.store.plans().iter().map(text).collect();
        all.sort();
        all
    }

    /// What's wrong, when nothing is changed.
    fn refused(&self, except: &[&str], changes: &[Change]) -> String {
        let before = self.texts();
        let why = self.change(except, changes).unwrap_err();
        assert_eq!(self.texts(), before);
        why
    }
}

fn version(version: &str) -> Change {
    Change { version: version.into(), ..Change::new(Action::Version) }
}

fn not_ready(reason: &str) -> Change {
    Change { reason: reason.into(), ..Change::new(Action::NotReady) }
}

fn round(round: &str) -> Change {
    Change { round: round.into(), ..Change::new(Action::Round) }
}

#[test]
fn every_plan_changes_but_for_the_ones_left_out_and_the_answers_stay() {
    let town = Town::new();
    town.store.answer_step("Town", "two", "nice", Some((Verdict::Done, "Yes, a lot")), true).unwrap();
    town.store.answer_step("Town", "two", "look", Some((Verdict::Done, "")), true).unwrap();
    let four = town.plan("four").plan;
    let after = town.change(&["`One`"], &[version("1.1"), not_ready("a fix is being merged")]).unwrap();
    assert_eq!((after.changed, after.left_out), (vec!["two".into(), "three".into()], vec!["one".into()]));
    assert_eq!((after.round.as_str(), after.same.len(), after.archived.len()), ("The big build", 0, 0));
    for name in ["two", "three"] {
        let plan = town.plan(name).plan;
        assert_eq!((plan.version.as_str(), plan.not_ready.as_str()), ("1.1", "a fix is being merged"));
        assert_eq!((plan.round.as_str(), plan.steps().count()), ("The big build", 2));
    }
    let one = town.plan("one").plan;
    assert_eq!((one.version.as_str(), one.not_ready.as_str()), ("1.0", ""));
    assert_eq!(town.plan("four").plan, four);
    let two = town.plan("two");
    assert_eq!((two.answers.len(), two.answers["nice"].text.as_str()), (2, "Yes, a lot"));
    // What they said about the other version is kept as an earlier time too, as when one plan changes.
    assert!(town.store.earlier("Town", "two")[0].text.contains("Yes, a lot"));
    assert!(town.store.earlier("Town", "three").is_empty());

    // Only one of them had something to change.
    let after = town.change(&[], &[version("1.1")]).unwrap();
    assert_eq!((after.changed, after.same), (vec!["one".into()], vec!["two".into(), "three".into()]));
    let after = town.change(&[], &[Change::new(Action::Ready)]).unwrap();
    assert_eq!((after.changed, after.same), (vec!["two".into(), "three".into()], vec!["one".into()]));
    assert!(town.store.plans().iter().all(|plan| plan.plan.not_ready.is_empty()));
}

#[test]
fn whats_wrong_in_all_of_them_is_only_said_once() {
    let town = Town::new();
    let why = town.refused(&[], &[version("the new one"), not_ready(&"long ".repeat(50))]);
    assert_eq!(why.matches("Write the app's new version").count(), 1, "{why}");
    assert!(why.contains("\n- Why it isn't ready is 249 letters long") && !why.contains("`one`"), "{why}");
}

#[test]
fn a_plan_that_cant_be_saved_leaves_the_others_as_they_were() {
    let town = Town::new();
    // It's written by way of a file with this name.
    fs::create_dir_all(town.plan("three").file.with_extension("tmp")).unwrap();
    let why = town.refused(&[], &[version("1.1")]);
    assert!(why.starts_with("Nothing is changed, because `three` can't be saved: "), "{why}");
}

#[test]
fn a_name_that_isnt_there_changes_nothing() {
    let town = Town::new();
    let why = town.refused(&["one", "build", "four"], &[version("1.1")]);
    assert!(why.contains("aren't in the round \"The big build\": `build`, `four`. Its plans: `one`, `two`, `three`."));
    assert!(
        town.refused(&["one", "two", "three"], &[version("1.1")]).contains("all of the round's plans are left out")
    );
    let other = |project: &str| town.store.change_round(project, "Spring", &[], &[version("1.1")]).unwrap_err();
    let why = other("Town").to_string();
    assert!(why.contains("no round called \"Spring\"") && why.contains("\"The big build\"") && why.contains("small"));
    assert!(other("Village").to_string().contains("no plan for Village is in a round"));
}

#[test]
fn plans_in_the_archive_stay_as_they_are() {
    let town = Town::new();
    let file = town.plan("two").file;
    let old = fs::read_to_string(&file).unwrap().replace("Order: 2\n", "Order: 2\nReplaced by: three\n");
    fs::write(&file, &old).unwrap();
    let after = town.change(&["two"], &[version("1.1"), round("Spring")]).unwrap();
    assert_eq!((after.changed, after.archived), (vec!["one".into(), "three".into()], vec!["two".into()]));
    assert!(after.left_out.is_empty());
    assert_eq!(fs::read_to_string(&file).unwrap(), old);
}

#[test]
fn a_round_gets_another_name_and_only_joins_one_where_its_places_are_free() {
    let town = Town::new();
    let why = town.refused(&[], &[round("the small build")]);
    assert!(why.contains("\n- `three`: There's a round called \"The small build\" already, and `four` has"), "{why}");
    let rounds = || ["one", "two", "three", "four"].map(|name| (town.plan(name).plan.round, town.plan(name).number()));
    town.change(&["three"], &[round("The small build")]).unwrap();
    let small = |order: u32| ("The small build".to_string(), order);
    assert_eq!(rounds(), [small(1), small(2), ("The big build".into(), 3), small(3)]);
    // Its own name, with other capitals.
    town.change(&[], &[round("The Big Build")]).unwrap();
    assert_eq!(rounds()[2], ("The Big Build".into(), 3));
}
