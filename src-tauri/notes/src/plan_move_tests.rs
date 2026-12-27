use chrono::Local;

use super::*;
use crate::note::Note;
use crate::plan_answers::Verdict;
use crate::runs::Run;

const LONG: &str = "# The big build\nBranch: big-build\n\nEverything is new.\n\n## Build\n1. Pull and build [id: build]\n  \
                    Run: git pull\n  Ask: Did it work?\n2. If no: Tell me why [id: why]\n\n## The sea\n- Boats have lights: `day 22:00` [id: boats]\n  \
                    See: A lamp on each\n- The fish jump\n\n## Questions\n- Is it too dark? [id: dark]\n";
const SEA: &str =
    "# The sea at night\nBranch: big-build\nRound: Night\nOrder: 1\n\n## The sea\n- Look at the waves [id: waves]\n";

struct Town {
    _folder: tempfile::TempDir,
    store: Store,
}

fn step(id: &str, to: &str) -> Change {
    let change = serde_json::json!({ "action": "move", "id": id, "to": to });
    serde_json::from_value(change).unwrap()
}

impl Town {
    /// A long plan, and a new one that's called "sea".
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        let town = Self { _folder: folder, store };
        town.write("long", LONG);
        town.write("sea", SEA);
        town
    }

    fn write(&self, name: &str, text: &str) {
        let folder = self.store.root().join("Town/plans");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(format!("{name}.md")), text).unwrap();
    }

    fn text(&self, name: &str) -> String {
        fs::read_to_string(self.plan(name).file).unwrap()
    }

    fn plan(&self, name: &str) -> ListedPlan {
        self.store.plan("Town", name).unwrap()
    }

    fn keys(&self, name: &str) -> Vec<String> {
        self.plan(name).plan.steps().map(|step| step.key.clone()).collect()
    }

    fn say(&self, name: &str, key: &str, verdict: Verdict, text: &str) {
        self.store.answer_step("Town", name, key, Some((verdict, text)), true).unwrap();
    }

    fn make(&self, changes: &[Change]) -> std::result::Result<ListedPlan, String> {
        self.store.change_plan("Town", "long", changes, true).map(|it| it.0).map_err(|problem| problem.to_string())
    }

    /// Why nothing moves.
    fn refused(&self, changes: &[Change]) -> String {
        let texts = || ["long", "sea"].map(|name| self.text(name));
        let before = texts();
        let why = self.make(changes).unwrap_err();
        assert_eq!(texts(), before);
        why
    }
}

#[test]
fn a_step_takes_along_all_you_said_about_it() {
    let town = Town::new();
    let note = Note { text: "No lamps".into(), ..Note::default() };
    town.store.wrong_at("Town", "long", "boats", &note, Local::now()).unwrap();
    town.write("long", &LONG.replace("[id: boats]", "[again: more lamps] [id: boats]"));
    town.say("long", "boats", Verdict::Done, "");
    town.say("long", "the fish jump", Verdict::Skipped, "");
    town.store.told_results("Town", "long", &[]).unwrap();
    let long = town.make(&[step("boats", "sea"), step("The fish jump", "`sea`")]).unwrap();

    assert_eq!(town.keys("sea"), ["waves", "boats", "the fish jump"]);
    let text = "- Look at the waves [id: waves]\n- Boats have lights: `day 22:00` [again: more lamps] [id: boats]\n  \
                See: A lamp on each\n- The fish jump [id: the fish jump]\n";
    assert!(town.text("sea").ends_with(text), "{}", town.text("sea"));
    let sea = town.plan("sea");
    let said = &sea.answers["boats"];
    assert_eq!((said.verdict, said.told, said.again.as_str()), (Verdict::Done, true, "more lamps"));
    assert_eq!((said.before[0].verdict, said.before[0].text.as_str()), (Verdict::Wrong, "No lamps"));
    assert_eq!(sea.answers["the fish jump"].verdict, Verdict::Skipped);
    // The note you made there goes along, and its page says so.
    let note = town.store.list().remove(0);
    assert_eq!((note.note.plan.as_str(), note.note.step.as_str()), ("sea", "boats"));
    assert!(fs::read_to_string(note.folder.join("note.md")).unwrap().contains("sea"));

    // The heading had nothing else under it. Nothing is left of the steps, and it isn't an earlier time that's over.
    assert!(!town.text("long").contains("The sea"));
    assert!(long.answers.is_empty() && long.before.is_empty());
    assert!(town.store.earlier("Town", "long").is_empty());
}

#[test]
fn a_question_goes_with_the_steps_for_its_answers_and_a_new_heading() {
    let town = Town::new();
    town.say("long", "build", Verdict::Done, "No");
    let why = town.refused(&[step("build", "sea")]);
    assert!(
        why.contains("At \"2. If no: Tell me why [id: why]\" in the plan: There's no step with an `Ask:`"),
        "{why}"
    );
    let why = town.refused(&[step("why", "sea")]);
    assert!(why.contains("In `sea`: Change 1") && why.contains("There's no step with an `Ask:`"), "{why}");
    town.make(&[step("build", "sea"), step("why", "sea"), step("dark", "sea")]).unwrap();
    let text = town.text("sea");
    let new = "\n\n## Build\n- Pull and build [id: build]\n  Run: git pull\n  Ask: Did it work?\n- If no: Tell me why [id: why]\n\n\
               ## Questions\n- Is it too dark? [id: dark]\n";
    assert!(text.ends_with(new), "{text}");
    let sea = town.plan("sea");
    let why = sea.step("why").unwrap();
    assert!(sea.counts(why) && why.only.is_some());
}

#[test]
fn it_goes_where_the_change_says() {
    let town = Town::new();
    let first = Change { after: "waves".into(), ..step("dark", "sea") };
    let second = Change { section: "Wishes".into(), ..step("boats", "sea") };
    town.make(&[first, second]).unwrap();
    assert!(town.text("sea").ends_with(
        "- Look at the waves [id: waves]\n- Is it too dark? [id: dark]\n\n## Wishes\n- Boats have lights: `day 22:00` [id: boats]\n  See: A lamp on each\n"
    ));
    let nowhere = Change { after: "whales".into(), ..step("build", "sea") };
    assert!(town.refused(&[nowhere]).contains("Say where in `sea` it goes"));
}

#[test]
fn a_step_that_the_new_plan_has_only_gets_your_answer() {
    let town = Town::new();
    town.write("sea", "# The sea at night\n\n- Every boat has a lamp [id: boats]\n- Fish [id: fish]\n");
    town.say("long", "boats", Verdict::Wrong, "One is dark");
    town.make(&[step("boats", "sea")]).unwrap();
    let sea = town.plan("sea");
    assert_eq!((sea.answers["boats"].text.as_str(), sea.plan.steps().count()), ("One is dark", 2));
    assert_eq!(sea.step("boats").unwrap().text, "Every boat has a lamp");
    assert!(town.plan("long").step("boats").is_none());

    // Neither of two answers is thrown away.
    town.write("sea", &SEA.replace("waves]", "dark]"));
    town.say("long", "dark", Verdict::Done, "Yes");
    town.say("sea", "dark", Verdict::Done, "No");
    assert!(town.refused(&[step("dark", "sea")]).contains("The person answered `dark` in both plans."));
    town.say("sea", "dark", Verdict::Done, "Yes");
    town.make(&[step("dark", "sea")]).unwrap();
}

#[test]
fn a_plan_whose_steps_have_all_moved_is_in_the_archive() {
    let town = Town::new();
    town.write("rest", "# The rest\n\n- Look [id: look]\n");
    town.say("long", "boats", Verdict::Done, "");
    let all = [("boats", "sea"), ("The fish jump", "sea"), ("build", "rest"), ("why", "rest"), ("dark", "rest")];
    let long = town.make(&all.map(|(id, to)| step(id, to))).unwrap();
    assert!(long.archived && long.unreadable.is_empty());
    assert_eq!(long.plan.newer, ["sea", "rest"]);
    assert_eq!((long.plan.title.as_str(), long.plan.steps().count()), ("The big build", 0));
    assert!(town.plan("sea").answers.contains_key("boats"));
}

#[test]
fn how_its_commands_went_goes_along() {
    let town = Town::new();
    town.write("sea", "# The sea\n\n- Set sail [id: sail]\n  Run: npm run sail\n");
    let run = |plan: &str, step: &str, command: &str| {
        let run = Run { step: step.into(), command: command.into(), ..Run::default() };
        let run = town.store.start_run("Town", plan, run).unwrap().0;
        fs::write(town.store.printed_file("Town", plan, run.number).unwrap(), command).unwrap();
        run
    };
    run("sea", "sail", "npm run sail");
    let pulled = run("long", "build", "git pull");
    let both = [step("build", "sea"), step("why", "sea")];
    assert!(town.refused(&both).contains("Change 1: Its command is running now."));
    town.store.end_run("Town", "long", &Run { state: State::Worked, ..pulled }).unwrap();
    town.make(&both).unwrap();
    let runs = town.store.runs("Town", "sea");
    assert_eq!(runs.iter().map(|run| (run.number, run.step.as_str())).collect::<Vec<_>>(), [(1, "sail"), (2, "build")]);
    assert_eq!(fs::read_to_string(town.store.printed_file("Town", "sea", 2).unwrap()).unwrap(), "git pull");
    assert!(
        town.store.runs("Town", "long").is_empty() && !town.store.printed_file("Town", "long", 1).unwrap().exists()
    );
}

#[test]
fn a_step_with_several_notes_moves_as_a_whole() {
    let town = Town::new();
    let note = |text: &str| {
        let note = Note { text: text.into(), ..Note::default() };
        town.store.create("Town", &note, Local::now()).unwrap().id
    };
    let [one, two] = ["One", "Two"].map(note);
    town.write("long", &LONG.replace("[id: boats]", &format!("[note: {one}, {two}] [id: boats]")));
    town.say("long", &format!("boats [{two}]"), Verdict::Done, "");
    town.make(&[step("boats", "sea")]).unwrap();
    let sea = town.plan("sea");
    assert_eq!(town.keys("sea"), ["waves".to_string(), format!("boats [{one}]"), format!("boats [{two}]")]);
    assert_eq!(sea.answers.keys().collect::<Vec<_>>(), [&format!("boats [{two}]")]);
}

#[test]
fn it_only_moves_to_a_plan_you_see_and_never_mixes_up_two_steps() {
    let town = Town::new();
    let why = |to: &str| town.refused(&[step("boats", to)]);
    assert!(why("").contains("Write the name of the plan that it goes to in `to`."));
    assert!(why("long").contains("It's in that plan already."));
    assert!(why("whales").contains("There's no plan called \"whales\" to move it to."));
    assert!(town.refused(&[step("whales", "sea")]).contains("The steps in the plan:\n- Build: [id: build] [id: why]"));
    // The second one would go by what the first one did, and get its answer.
    town.write("long", "# Look\n\n## The sea\n- Look\n- Walk\n- Look\n");
    assert!(town.refused(&[step("look", "sea")]).contains("Another step in `long` has the same words and no id."));
    town.write("sea", &SEA.replace("Round: Night\nOrder: 1", "Replaced by: long"));
    assert!(town.refused(&[step("walk", "sea")]).contains("`sea` is in the archive"));
}
