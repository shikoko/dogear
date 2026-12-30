use chrono::{TimeDelta, TimeZone};

use super::*;
use crate::plan::read;
use crate::plan_answers::Verdict;
use crate::plan_change::Change;
use crate::plan_check::mistakes;
use crate::plan_parts::What;

const PLAN: &str = "# Rain\nBranch: rain\nVersion: 0.4\n\n## Walk\n- Compare the frame rate [id: rate]\n  Do: Make it rain: `weather rain`\n  \
                    Picture:\n  Do: Stop the rain: `weather clear`\n  Picture: The dry street\n- Look up [id: up]\n- The lamps [id: lamps]\n";

struct Town {
    store: Store,
    _folder: tempfile::TempDir,
}

impl Town {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let town = Self { store: Store::new(folder.path().to_path_buf()), _folder: folder };
        town.send(PLAN);
        town
    }

    fn send(&self, plan: &str) -> String {
        self.store.add_plan("Town", plan, Local::now()).unwrap().name
    }

    fn plan(&self) -> ListedPlan {
        self.store.plan("Town", "rain").unwrap()
    }

    /// Takes one at this second.
    fn take(&self, second: i64, key: &str, after: usize, did: &str, words: &str) -> String {
        let at = Local.with_ymd_and_hms(2026, 12, 30, 14, 40, 0).unwrap() + TimeDelta::seconds(second);
        let shot = Shot { step: key.into(), after, did: did.into(), words: words.into(), ..Shot::default() };
        self.store.add_picture("Town", "rain", shot, (b"large", Some(b"small")), at).unwrap();
        at.format("%Y-%m-%d-%H%M%S-000.png").to_string()
    }

    fn file(&self, plan: &str, name: &str) -> PathBuf {
        self.store.root().join("Town").join("plans").join(format!("{plan}.pictures")).join(name)
    }

    fn results(&self) -> String {
        self.store.results("Town", Some("rain")).unwrap().text
    }
}

fn names(plan: &ListedPlan, key: &str) -> Vec<String> {
    plan.pictures.get(key).into_iter().flatten().map(|picture| picture.name.clone()).collect()
}

#[test]
fn a_plan_can_ask_for_a_picture() {
    let plan = read(PLAN);
    let parts: Vec<_> = plan.steps().next().unwrap().parts.iter().map(|part| (part.what, part.text.as_str())).collect();
    let rain = [(What::Do, "Make it rain"), (What::Picture, "")];
    assert_eq!(parts, [rain, [(What::Do, "Stop the rain"), (What::Picture, "The dry street")]].concat());
    assert_eq!(mistakes(PLAN), []);
    // What's found in the words is still found.
    let words = read("- Pull the rope. The bell rings\n  Picture:").steps().next().unwrap().clone();
    assert_eq!((words.title.as_str(), words.parts.len()), ("Pull the rope", 2));
    assert_eq!((words.parts[0].what, words.parts[1].what), (What::See, What::Picture));

    let long = "a".repeat(61);
    let wrong = format!(
        "Picture: alone\n- Look\n  Picture: `go`\n  Picture: {long}\n- Stop: Tell me\n  Picture:\n\n## Questions\n- Why?\n  Picture:"
    );
    let found: Vec<_> = mistakes(&wrong).into_iter().map(|it| it.line).collect();
    assert_eq!(found, [1, 3, 4, 6, 10], "{:#?}", mistakes(&wrong));
    // Each has a number, of which there are nine.
    let ten = format!("- Look: `one`\n{}", "  Picture:\n".repeat(9));
    assert!(mistakes(&ten)[0].words.contains("10 commands"));
}

#[test]
fn a_picture_is_kept_with_its_step_and_the_agent_is_told() {
    let town = Town::new();
    let rain = town.take(1, "rate", 1, "weather rain", "Make it rain");
    let dry = town.take(2, "rate", 4, "", "The dry street");
    let plan = town.plan();
    assert_eq!((names(&plan, "rate"), plan.on.as_str(), plan.begun), (vec![rain.clone(), dry], "rate", true));
    assert!(names(&plan, "up").is_empty() && plan.answers.is_empty());
    let first = &plan.pictures["rate"][0];
    assert_eq!((fs::read(&first.file).unwrap(), fs::read(&first.small).unwrap()), (b"large".into(), b"small".into()));
    let words = serde_json::to_value(&plan).unwrap()["pictures"]["rate"][0].clone();
    assert_eq!((words["after"].as_u64(), words["words"].as_str()), (Some(1), Some("Make it rain")));

    // A step that's fine has its pictures in the results too.
    town.store.answer_step("Town", "rain", "rate", Some((Verdict::Done, "")), true).unwrap();
    let told = town.results();
    let path = town.file("rain", &rain).display().to_string();
    assert!(told.contains(&format!("\n  Picture \"Make it rain\", after `weather rain`: {path}\n")), "{told}");
    assert!(told.contains("\n  Picture \"The dry street\": ") && told.contains("`see_pictures` takes their paths"));

    town.store.delete_picture("Town", "rain", "../rain.md").unwrap();
    town.store.delete_picture("Town", "rain", &rain).unwrap();
    assert_eq!(names(&town.plan(), "rate").len(), 1);
    assert!(!town.file("rain", &rain).exists() && !town.file("rain", &small_name(&rain)).exists());
    assert!(town.plan().file.exists());
    let nowhere = Shot { step: "gone".into(), ..Shot::default() };
    assert!(town.store.add_picture("Town", "rain", nowhere, (b"a", None), Local::now()).is_err());
}

#[test]
fn a_picture_says_how_fast_the_app_ran() {
    let town = Town::new();
    let performance = Performance::of(&[("gpuMs".to_string(), 15.6.into())].into_iter().collect());
    let shot = Shot { step: "rate".into(), words: "Make it rain".into(), performance, ..Shot::default() };
    town.store.add_picture("Town", "rain", shot, (b"large", None), Local::now()).unwrap();
    town.take(1, "rate", 4, "", "The dry street");
    town.store.answer_step("Town", "rain", "rate", Some((Verdict::Done, "")), true).unwrap();
    let told = town.results();
    let line = |start: &str| told.lines().skip_while(|line| !line.contains(start)).nth(1).unwrap().to_string();
    assert_eq!(line("\"Make it rain\""), "  How fast the app ran: GPU 15.6 ms.", "{told}");
    assert_eq!(told.matches("How fast").count(), 1, "{told}");
    // Anything else there doesn't cost the person their pictures.
    let odd: Shot = serde_json::from_str(r#"{ "step": "rate", "performance": 7 }"#).unwrap();
    assert!(odd.performance.is_empty() && odd.step == "rate");
}

#[test]
fn a_picture_is_only_ever_one_of_the_plans_own() {
    let town = Town::new();
    let own = town.take(1, "rate", 0, "", "");
    let kept = town.plan().file.with_extension("json");
    let mut answers: serde_json::Value = serde_json::from_str(&fs::read_to_string(&kept).unwrap()).unwrap();
    for name in ["../rain.md", "/etc/passwd", ".."] {
        answers["pictures"][name] = answers["pictures"][&own].clone();
    }
    fs::write(&kept, answers.to_string()).unwrap();
    let plan = town.plan();
    assert_eq!(names(&plan, "rate"), std::slice::from_ref(&own));
    assert_eq!(town.store.pictures_to_send(&plan).unwrap().1, [own]);
}

#[test]
fn a_step_thats_tested_again_starts_without_pictures() {
    let town = Town::new();
    let first = town.take(1, "rate", 0, "", "");
    town.store.answer_step("Town", "rain", "rate", Some((Verdict::Done, "")), true).unwrap();
    // Other words change nothing.
    town.send(&PLAN.replace("Compare the frame rate", "How fast is it?"));
    assert_eq!(names(&town.plan(), "rate"), std::slice::from_ref(&first));
    town.send(&PLAN.replace("[id: rate]", "[id: rate] [again: faster rain]"));
    assert!(town.plan().pictures.is_empty() && !town.results().contains("Picture"));
    // The earlier time says where it is, so it's still there.
    let earlier = town.store.earlier("Town", "rain").pop().unwrap().text;
    assert!(earlier.contains(&format!("Picture: {}", town.file("rain", &first).display())), "{earlier}");
    assert!(town.file("rain", &first).exists());
    let second = town.take(2, "rate", 0, "", "");
    assert_eq!(names(&town.plan(), "rate"), [second]);
}

#[test]
fn a_step_that_checks_several_notes_has_them_once() {
    let town = Town::new();
    let note = |text: &str| {
        let note = crate::note::Note { text: text.into(), ..Default::default() };
        town.store.create("Town", &note, Local::now()).unwrap().id
    };
    let (one, two) = (note("One"), note("Two"));
    town.send(&PLAN.replace("- Look up [id: up]", &format!("- Look up [id: up] [note: {one}, {two}]")));
    let keys: Vec<_> =
        town.plan().plan.steps().map(|step| step.key.clone()).filter(|key| key.starts_with("up")).collect();
    let picture = town.take(1, &keys[1], 0, "", "");
    let plan = town.plan();
    assert!(keys.len() == 2 && keys.iter().all(|key| names(&plan, key) == [picture.clone()]));
    assert_eq!(town.results().matches("Picture: ").count(), 1);
}

#[test]
fn pictures_go_along_when_their_step_moves() {
    let town = Town::new();
    let (picture, stays) = (town.take(1, "lamps", 0, "", ""), town.take(2, "up", 0, "", ""));
    town.send("# The lamps\nBranch: lamps\n\n## Walk\n- Wave [id: wave]\n");
    let change = serde_json::json!({ "action": "move", "id": "lamps", "to": "lamps" });
    let change: Change = serde_json::from_value(change).unwrap();
    town.store.change_plan("Town", "rain", &[change], true).unwrap();
    let there = town.store.plan("Town", "lamps").unwrap();
    assert_eq!(names(&there, "lamps"), std::slice::from_ref(&picture));
    for name in [picture.clone(), small_name(&picture)] {
        assert!(town.file("lamps", &name).exists() && !town.file("rain", &name).exists());
    }
    assert!(town.file("rain", &stays).exists() && names(&town.plan(), "up") == [stays]);
}
