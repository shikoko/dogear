use chrono::Local;

use super::*;
use crate::plan::{self, read};
use crate::plan_answers::Verdict;
use crate::plan_change::{Action, Change};
use crate::plan_check::mistakes;
use crate::store::Store;

const PLAN: &str = "# Rain\nBranch: rain\nVersion: 0.4\n\nIt can rain now.\n\n- Pull [id: pull]\n- Look up [id: up]\n";
const WHY: &str = "Not ready: a fix for the lamps is being merged";

struct Town {
    store: Store,
    _folder: tempfile::TempDir,
}

impl Town {
    fn new(plan: &str) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let town = Self { store: Store::new(folder.path().to_path_buf()), _folder: folder };
        town.send(plan);
        town
    }

    fn send(&self, plan: &str) {
        self.store.add_plan("Town", plan, Local::now()).unwrap();
    }

    fn plan(&self) -> ListedPlan {
        self.store.plan("Town", "rain").unwrap()
    }

    fn done(&self, key: &str) {
        self.store.answer_step("Town", "rain", key, Some((Verdict::Done, "")), true).unwrap();
    }

    fn change(&self, action: Action, reason: &str) -> Result<String, String> {
        let change =
            serde_json::from_value::<Change>(serde_json::json!({ "action": action, "reason": reason })).unwrap();
        let changed = self.store.change_plan("Town", "rain", &[change], true);
        changed.map_err(|problem| problem.to_string())?;
        Ok(std::fs::read_to_string(self.plan().file).unwrap())
    }
}

fn found(text: &str) -> Vec<(usize, String)> {
    mistakes(text).into_iter().map(|it| (it.line, it.words)).collect()
}

#[test]
fn a_plan_says_why_it_isnt_ready() {
    let plan = read(&PLAN.replace("\n\nIt", &format!("\n{WHY}\n\nIt")));
    assert_eq!(plan.not_ready, "a fix for the lamps is being merged");
    assert_eq!((plan.sections[0].about.as_str(), plan.steps().count()), ("It can rain now.", 2));
    assert_eq!(read("**Not ready:** the build `0.5` is running\n- Look").not_ready, "the build 0.5 is running");
    // In a step or after one, it's what the step says.
    for text in [PLAN, "- Look\n  See: Not ready: wait", "- Look\n\nNot ready: a fix"] {
        assert_eq!(read(text).not_ready, "", "{text}");
    }
    let sent = serde_json::to_value(plan).unwrap();
    assert_eq!(sent["notReady"], "a fix for the lamps is being merged");
}

#[test]
fn what_is_wrong_with_the_reason_is_said() {
    assert_eq!(found(&format!("# Rain\n{WHY}\n- Look\n  See: Not ready: wait")), []);
    let long = "a".repeat(201);
    let text = format!("# Rain\nNot ready:\nNot ready: {long}\n- Look\n\nNot ready: a fix");
    let found = found(&text);
    assert_eq!(found.iter().map(|(line, _)| *line).collect::<Vec<_>>(), [2, 3, 6], "{found:#?}");
    assert!(found[0].1.starts_with("Say why the plan isn't ready"));
    assert!(found[1].1.contains("201 letters long, and 200 is the most"));
    assert!(found[2].1.contains("under the title and before the first step"));
}

#[test]
fn its_answers_stay_while_it_waits() {
    let town = Town::new(PLAN);
    town.done("pull");
    assert!(!town.plan().is_waiting());
    let text = town.change(Action::NotReady, " a fix for the lamps is being merged ").unwrap();
    assert_eq!(text, PLAN.replace("0.4\n", &format!("0.4\n{WHY}\n")));
    let plan = town.plan();
    assert!(plan.is_waiting() && plan.is_live() && plan.answers.len() == 1 && plan.on == "up");

    // Another reason takes the place of the one before.
    let text = town.change(Action::NotReady, "the build is running").unwrap();
    assert!(text.contains("0.4\nNot ready: the build is running\n\nIt"), "{text}");
    for text in [town.change(Action::Ready, ""), town.change(Action::Ready, "")] {
        assert_eq!(text.unwrap(), PLAN);
    }
    assert!(!town.plan().is_waiting() && town.plan().answers.len() == 1);

    for (reason, words) in [("", "Say why"), ("a\nb", "on one line"), (&*"a".repeat(201), "201 letters")] {
        let why = town.change(Action::NotReady, reason).unwrap_err();
        assert!(why.starts_with("Nothing is changed.") && why.contains(words), "{why}");
    }
    // A text can't say it either.
    let text = Change { text: "Not ready: a fix.".into(), ..serde_json::from_str(r#"{ "action": "text" }"#).unwrap() };
    assert!(town.store.change_plan("Town", "rain", &[text], true).is_err());
}

#[test]
fn a_plan_with_nothing_left_waits_for_nothing() {
    let waits = PLAN.replace("0.4\n", &format!("0.4\n{WHY}\n"));
    let town = Town::new(&waits);
    assert!(town.plan().is_waiting());
    town.store.end_plan("Town", "rain", true).unwrap();
    assert!(!town.plan().is_waiting());
    town.store.end_plan("Town", "rain", false).unwrap();
    assert!(town.plan().is_waiting());
    ["pull", "up"].iter().for_each(|key| town.done(key));
    assert!(!town.plan().is_waiting());
    // Sent again without the line, it's ready.
    town.send(&format!("{waits}- The dog\n"));
    assert!(town.plan().is_waiting());
    town.send(&format!("{PLAN}- The dog\n"));
    assert!(!town.plan().is_waiting() && town.plan().answers.len() == 2);
}

#[test]
fn a_line_without_a_title_over_it_goes_first() {
    let mut draft = crate::plan_draft::Draft::new("- Look\n");
    assert!(draft.put_about(0, About::NotReady, "a fix"));
    assert_eq!(draft.text(), "Not ready: a fix\n- Look\n");
    assert!(draft.take_about(About::NotReady) && draft.text() == "- Look\n");
    assert_eq!(plan::read(&draft.text()).steps().count(), 1);
}
