use super::*;
use crate::plan_answers::Verdict;
use std::fs;
use std::time::SystemTime;

const STEPS: &str = "- Pull\n- Build\n- The bench\n";

struct Town {
    store: Store,
    _folder: tempfile::TempDir,
}

impl Town {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        Self { store, _folder: folder }
    }

    /// As an agent does it. `ago` is in minutes.
    fn write(&self, project: &str, name: &str, title: &str, ago: u64) {
        let folder = self.store.plans_folder(project);
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join(format!("{name}.md"));
        fs::write(&file, format!("# {title}\n{STEPS}")).unwrap();
        let at = SystemTime::now() - Duration::from_secs(ago * 60);
        fs::File::options().write(true).open(file).unwrap().set_modified(at).unwrap();
    }

    /// The last one is the newest.
    fn write_all(&self, titles: &[&str]) {
        for (at, title) in titles.iter().enumerate() {
            self.write("Town", &format!("plan-{}", (b'a' + at as u8) as char), title, 60 - at as u64);
        }
    }

    fn listed(&self) -> Vec<String> {
        self.store.plans_in_order().into_iter().map(|plan| plan.plan.title).collect()
    }

    fn live(&self, project: Option<&str>) -> Option<String> {
        self.store.live_plan(project).map(|plan| plan.plan.title)
    }

    fn name(&self, title: &str) -> String {
        self.store.plans().into_iter().find(|plan| plan.plan.title == title).unwrap().name
    }

    fn go_to(&self, title: &str) {
        self.store.go_to_step("Town", &self.name(title), "build").unwrap();
    }

    fn finish(&self, project: &str, title: &str) {
        let name = self.name(title);
        for key in ["pull", "build", "the bench"] {
            self.store.answer_step(project, &name, key, Some((Verdict::Done, "")), true).unwrap();
        }
        assert_eq!(self.live(Some(project)).as_deref(), Some(title), "its results aren't copied yet");
        self.store.told_results(project, &name, &[]).unwrap();
    }
}

#[test]
fn a_title_says_which_part_it_is() {
    let part = |words: &str| part_in(words).map(|part| (part.number, part.of));
    for words in ["Rain, part 2 of 5", "Part 2 of 5: the well", "Rain (2/5)", "2/5 Rain", "feature-rain-2-of-5"] {
        assert_eq!(part(words), Some((2, Some(5))), "{words}");
    }
    for words in ["Part 2: the well", "The well, PART 2", "2. The well", "2) The well", "2: The well", "rain-part-2"] {
        assert_eq!(part(words), Some((2, None)), "{words}");
    }
    let others = [
        "Rain",
        "2 lamps",
        "0.4.12",
        "Dogear 2",
        "2026-12-24 184210 Rain",
        "24/12",
        "Part of the well",
        "feature/2-lamps",
        "",
    ];
    for words in others {
        assert_eq!(part(words), None, "{words}");
    }
}

#[test]
fn the_parts_of_a_round_are_together_and_in_order() {
    let town = Town::new();
    town.write_all(&["Snow", "Part 2 of 3: well", "Part 1 of 3: town", "Bag", "Part 3 of 3: rain"]);
    assert_eq!(town.listed(), ["Part 1 of 3: town", "Part 2 of 3: well", "Part 3 of 3: rain", "Bag", "Snow"]);
}

#[test]
fn plans_with_a_number_are_in_its_order_however_their_titles_say_it() {
    let town = Town::new();
    let build = |part: u32| format!("The next build, part {part} of 10");
    let titles: Vec<_> =
        (1..=10).map(build).chain([1, 20, 21, 9].map(|number| format!("{number}. The well"))).collect();
    town.write_all(&["Snow"].into_iter().chain(titles.iter().map(String::as_str)).collect::<Vec<_>>());
    town.write("Garden", "weeds", "3. Weeds", 90);
    let numbers = town.store.plans_in_order().into_iter().map(|plan| plan.part.map(|part| part.number));
    let in_order = [1, 1, 2, 3, 4, 5, 6, 7, 8, 9, 9, 10, 20, 21].map(Some);
    assert_eq!(numbers.collect::<Vec<_>>(), [&in_order[..], &[None, Some(3)]].concat());
    // The newest comes first, and after it the next number.
    assert_eq!(town.listed()[..2], ["1. The well".to_string(), build(1)]);
    assert_eq!(town.live(Some("Town")).unwrap(), "1. The well");
    town.finish("Town", "1. The well");
    assert_eq!(town.live(Some("Town")).unwrap(), build(2));
}

#[test]
fn the_parts_are_tested_one_after_the_other() {
    let town = Town::new();
    let [one, two, three] = ["Rain 1/3", "Rain 2/3", "Rain 3/3"];
    town.write_all(&[one, two, three]);
    assert_eq!(town.live(Some("Town")).unwrap(), one);
    town.finish("Town", one);
    assert_eq!(town.live(Some("Town")).unwrap(), two);
    // The one you go to yourself, also after your agent changed another.
    town.go_to(three);
    town.write("Town", &town.name(two), two, 0);
    assert_eq!(town.live(Some("Town")).unwrap(), three);
    town.finish("Town", three);
    town.finish("Town", two);
    assert_eq!(town.live(None), None);
}

#[test]
fn an_older_plan_is_only_shown_if_you_go_to_it() {
    let town = Town::new();
    town.write_all(&["Snow", "Rain"]);
    assert_eq!(town.live(Some("Town")).unwrap(), "Rain");
    town.go_to("Snow");
    assert_eq!(town.live(Some("Town")).unwrap(), "Snow");
    // Reading how one went isn't going to it.
    town.store.told_results("Town", &town.name("Rain"), &[]).unwrap();
    assert_eq!(town.live(Some("Town")).unwrap(), "Snow");
    town.finish("Town", "Snow");
    assert_eq!(town.live(Some("Town")).unwrap(), "Rain");

    let town = Town::new();
    town.write_all(&["Snow", "Rain"]);
    town.finish("Town", "Rain");
    assert_eq!(town.live(Some("Town")), None, "you left that one");
}

#[test]
fn the_newest_plan_of_the_app_is_shown_until_its_results_are_copied() {
    let town = Town::new();
    town.write("Town", "old", "Old", 90);
    town.write("Town", "rain", "Rain", 60);
    town.write("Garden", "weeds", "Weeds", 30);
    let names = town.store.plans().into_iter().map(|plan| plan.name);
    assert_eq!(names.collect::<Vec<_>>(), ["weeds", "rain", "old"]);
    assert_eq!((town.live(Some("Town")).unwrap(), town.live(None).unwrap()), ("Rain".into(), "Weeds".into()));
    assert_eq!(town.store.testing("Town").unwrap().1.key, "pull");
    assert!(town.store.testing("Elsewhere").is_none());
    town.finish("Town", "Rain");
    assert_eq!(town.live(Some("Town")).unwrap(), "Weeds");
    town.finish("Garden", "Weeds");
    assert!(town.live(None).is_none());
}

#[test]
fn a_note_made_long_after_isnt_about_the_plan() {
    let town = Town::new();
    town.write("Town", "rain", "Rain", 60 * 13);
    assert!(town.store.testing("Town").is_none());
    town.store.answer_step("Town", "rain", "pull", Some((Verdict::Done, "")), true).unwrap();
    assert_eq!(town.store.testing("Town").unwrap().1.key, "build");
}

#[test]
fn a_part_never_takes_another_ones_place() {
    let town = Town::new();
    let plan = |title: &str, steps: &str| {
        let text = format!("# {title}\nBranch: feature/rain\n{steps}");
        town.store.add_plan("Town", &text, chrono::Local::now()).unwrap().name
    };
    let first = plan("Rain, part 1 of 2", STEPS);
    let second = plan("Rain, part 2 of 2", "- The well\n");
    assert_ne!(first, second);
    assert_eq!(plan("The rain, part 1 of 2", STEPS), first);
    assert_eq!(town.listed(), ["The rain, part 1 of 2", "Rain, part 2 of 2"]);
}

#[test]
fn a_plan_that_isnt_ready_comes_after_the_ones_that_are() {
    let town = Town::new();
    let waits = "Rain, part 1 of 2\nNot ready: a fix is being merged\n";
    town.write_all(&[waits, "Rain, part 2 of 2"]);
    let shown = || town.store.live_plan(Some("Town")).map(|plan| plan.name);
    let about = || town.store.testing("Town").map(|(plan, _)| plan.name);
    assert_eq!((shown().as_deref(), about().as_deref()), (Some("plan-b"), Some("plan-b")));
    // You're told why when there's nothing else to test, and a note isn't about it.
    town.store.end_plan("Town", "plan-b", true).unwrap();
    assert_eq!((shown().as_deref(), about()), (Some("plan-a"), None));
    town.write("Town", "plan-a", "Rain, part 1 of 2", 60);
    assert_eq!((shown().as_deref(), about().as_deref()), (Some("plan-a"), Some("plan-a")));
}

#[test]
fn the_plans_of_a_round_are_in_its_order_whatever_they_are_called() {
    let town = Town::new();
    let write = |name: &str, title: &str, round: &str, ago: u64| {
        town.write("Town", name, &format!("{title}\n{round}"), ago);
    };
    write("a", "The sea at night", "Round: The big build\nOrder: 10", 60);
    write("b", "3. The well", "Round: the big build\nOrder: 2", 50);
    write("c", "Old part 1", "", 45);
    write("d", "The baker", "Round: The next build\nOrder: 1", 40);
    write("e", "The cats", "Round: The big build", 30);
    write("f", "The boats", "Round: The big build\nOrder: 1", 20);
    write("g", "Old part 2", "", 10);
    let all = ["Old part 1", "Old part 2", "The boats", "3. The well", "The sea at night", "The cats", "The baker"];
    assert_eq!(town.listed(), all);

    // It goes on with the one after yours, and then with what's left before it.
    town.go_to("3. The well");
    town.finish("Town", "3. The well");
    assert_eq!(town.live(None).as_deref(), Some("The sea at night"));
    town.finish("Town", "The sea at night");
    town.finish("Town", "The cats");
    assert_eq!(town.live(None).as_deref(), Some("The boats"));
    // The same round in another project is another one.
    town.write("Village", "a", "The mill\nRound: The big build\nOrder: 1", 5);
    assert_eq!(town.listed()[0], "The mill");
}

#[test]
fn every_project_has_its_own_plan_to_show_and_the_newest_is_for_all_the_others() {
    let town = Town::new();
    assert!(town.store.live_plans().is_empty());
    for (project, name, title, ago) in
        [("Town", "rain", "Rain", 9), ("Town", "snow", "Snow", 5), ("Paint", "red", "Red", 2)]
    {
        town.write(project, name, title, ago);
    }
    let all: Vec<_> = town.store.live_plans().into_iter().map(|plan| plan.plan.title).collect();
    assert_eq!(all, ["Red", "Snow"]);
    let live = |project| town.live(project).unwrap();
    assert_eq!(
        [live(Some("Town")), live(Some("Paint")), live(Some("Lantern")), live(None)],
        ["Snow", "Red", "Red", "Red"]
    );
}

#[test]
fn after_a_plan_comes_the_next_of_its_round_and_then_any_other_with_something_left() {
    let town = Town::new();
    for (name, order, ago) in [("sea", 1, 60), ("well", 2, 50), ("baker", 3, 40)] {
        town.write("Town", name, &format!("{name}\nRound: The big build\nOrder: {order}"), ago);
    }
    town.write("Town", "snow", "snow", 90);
    town.write("Paint", "red", "red", 5);
    let after = |name: &str| town.store.plan_after("Town", name).map(|plan| plan.name).unwrap_or_default();
    assert_eq!([after("sea"), after("well"), after("baker")], ["well", "baker", "sea"]);
    // What you're done with isn't next, also while its results aren't copied, and neither is one that isn't ready.
    for key in ["pull", "build", "the bench"] {
        town.store.answer_step("Town", "well", key, Some((Verdict::Done, "")), true).unwrap();
    }
    assert_eq!((after("sea"), after("well")), ("baker".into(), "baker".into()));
    town.write("Town", "baker", "baker\nNot ready: a fix is being merged\nRound: The big build\nOrder: 3", 40);
    assert_eq!((after("well"), after("sea")), ("sea".into(), "snow".into()));
    // An older one that you left can be next, as you ask for it yourself. Going to it makes it the one you're at.
    town.store.end_plan("Town", "sea", true).unwrap();
    assert_eq!(after("well"), "snow");
    town.go_to("snow");
    assert_eq!(town.live(Some("Town")).unwrap(), "snow");
    town.store.end_plan("Town", "snow", true).unwrap();
    assert_eq!(after("well"), "red");
    town.store.end_plan("Paint", "red", true).unwrap();
    assert_eq!((after("well"), after("one that's deleted")), (String::new(), String::new()));
}
