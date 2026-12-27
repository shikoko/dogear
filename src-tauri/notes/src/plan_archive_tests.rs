use chrono::Local;

use super::*;
use crate::plan_answers::Verdict;

const OLD: &str = "# The harbour\nBranch: harbour\n\nIt has boats now.\n\n- Boats [id: boats]\n- Fish [id: fish]\n- Nets [id: nets]\n";

struct Town {
    _folder: tempfile::TempDir,
    store: Store,
}

impl Town {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        let town = Self { _folder: folder, store };
        town.send(OLD);
        town
    }

    fn send(&self, plan: &str) -> String {
        self.store.add_plan("Town", plan, Local::now()).unwrap().name
    }

    fn plan(&self, name: &str) -> ListedPlan {
        self.store.plan("Town", name).unwrap()
    }

    /// Whether it worked, or why not.
    fn replace(&self, name: &str, by: &[&str]) -> Result<ListedPlan> {
        let by = by.iter().map(ToString::to_string).collect();
        let change = Change { by, ..serde_json::from_str(r#"{ "action": "replaced" }"#).unwrap() };
        self.store.change_plan("Town", name, &[change], true).map(|(plan, _)| plan)
    }

    fn answer(&self, name: &str, key: &str) {
        self.store.answer_step("Town", name, key, Some((Verdict::Done, "Three")), true).unwrap();
    }
}

fn small(title: &str, order: u32, steps: &str) -> String {
    format!("# {title}\nBranch: harbour\nRound: The big build\nOrder: {order}\n\n{steps}")
}

#[test]
fn a_replaced_plan_leaves_the_list_with_everything_in_it() {
    let town = Town::new();
    town.answer("harbour", "boats");
    town.store.told_results("Town", "harbour", &[]).unwrap();
    let new = [small("The fish, and more", 1, "- Fish [id: fish]\n"), small("The gulls", 2, "- Gulls [id: gulls]\n")];
    let [fish, gulls] = new.map(|plan| town.send(&plan));

    let old = town.replace("harbour", &[&format!("`{fish}`"), &gulls]).unwrap();
    assert!(old.archived && !old.is_live() && old.unreadable.is_empty());
    // A name can have a comma in it.
    assert_eq!(old.plan.newer, [fish.clone(), gulls]);
    assert_eq!((old.plan.title.as_str(), old.plan.sections[0].about.as_str()), ("The harbour", "It has boats now."));
    assert_eq!(old.answers["boats"].text, "Three");
    let left: Vec<_> = town.store.left_behind(&old).iter().map(|step| step.key.clone()).collect();
    assert_eq!(left, ["nets"]);
    assert_eq!(town.store.live_plan(Some("Town")).unwrap().name, fish);
    // Neither the results without a name nor a new plan for the branch are about it any more.
    assert_ne!(town.store.results("Town", None).unwrap().name, "harbour");
    assert_ne!(town.send("# Nets\nBranch: harbour\n\n- Nets [id: nets]\n"), "harbour");
    assert!(town.plan("harbour").archived);
}

#[test]
fn you_can_put_it_back_and_an_ai_cant_undo_that() {
    let town = Town::new();
    let [fish, gulls] = ["fish", "gulls"].map(|it| town.send(&format!("# {it}\nBranch: {it}\n\n- {it}\n")));
    town.replace("harbour", &[&fish]).unwrap();
    town.store.put_back("Town", "harbour").unwrap();
    let back = town.plan("harbour");
    assert!(!back.archived && back.is_live());
    // The answers you give then don't change that.
    town.answer("harbour", "boats");
    town.store.told_results("Town", "harbour", &[]).unwrap();
    assert!(!town.replace("harbour", &[&fish]).unwrap().archived);
    // Something else replaces it now.
    assert!(town.replace("harbour", &[&fish, &gulls]).unwrap().archived);
}

#[test]
fn only_plans_that_are_there_can_replace_one_and_your_answers_are_read_first() {
    let town = Town::new();
    let fish = town.send("# Fish\nBranch: fish\n\n- Fish\n");
    let why = |by: &[&str]| {
        let why = town.replace("harbour", by).unwrap_err().to_string();
        assert!(!town.plan("harbour").archived);
        why
    };
    assert!(why(&[]).contains("Write the names of the plans that replace this one in `by`."));
    assert!(why(&[&fish, "whales"]).contains("Change 1: There's no plan called \"whales\"."));
    assert!(why(&["harbour"]).contains("A plan can't replace itself."));
    town.answer("harbour", "boats");
    assert!(why(&[&fish]).contains("It has an answer that you haven't read."));
    town.store.told_results("Town", "harbour", &[]).unwrap();
    assert!(town.replace("harbour", &[&fish]).unwrap().archived);
    town.send("# Whales\nBranch: whales\n\n- Whales\n");
    let why = town.replace("whales", &["harbour"]).unwrap_err().to_string();
    assert!(why.contains("`harbour` is in the archive itself."), "{why}");
}

#[test]
fn only_a_line_under_the_title_says_that_a_plan_is_replaced() {
    let town = Town::new();
    for text in
        ["- Look\n  Replaced by: fish\n", "- Replaced by: fish\n- Look\n", "## Shops\nReplaced by: fish\n- Look\n"]
    {
        let name = town.send(&format!("# Shops\nBranch: shops\n\n{text}"));
        assert!(!town.plan(&name).archived, "{text}");
    }
}

#[test]
fn a_plan_in_the_archive_isnt_waiting_for_anything() {
    let town = Town::new();
    let fish = town.send("# Fish\nBranch: fish\nNot ready: a fix is being merged\n\n- Fish\n");
    assert!(town.plan(&fish).is_waiting());
    town.replace(&fish, &["harbour"]).unwrap();
    assert!(!town.plan(&fish).is_waiting());
    town.store.put_back("Town", &fish).unwrap();
    assert!(town.plan(&fish).is_waiting());
}
