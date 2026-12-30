//! What an agent can still read of a plan that changed.

use super::*;
use crate::note::{Note, Status};
use crate::plan_results::page_of;

const PLAN: &str = "# Rain\nBranch: rain\nVersion: 0.4\n\n## Walk\n- The lamps come on [id: lamps]\n- Look up\n- The bench [id: bench]\n\n\
                    ## Questions\n- Is it too heavy? [id: heavy]\n";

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

    fn send(&self, plan: &str) {
        assert_eq!(self.store.add_plan("Town", plan, Local::now()).unwrap().name, "rain");
    }

    fn answer(&self, key: &str, verdict: Verdict, text: &str) {
        self.store.answer_step("Town", "rain", key, Some((verdict, text)), true).unwrap();
    }

    fn wrong(&self, key: &str, text: &str) -> String {
        let note = Note { text: text.into(), ..Note::default() };
        self.store.wrong_at("Town", "rain", key, &note, Local::now()).unwrap();
        self.store.list().into_iter().find(|it| it.note.text == text).unwrap().id
    }

    fn plan(&self) -> ListedPlan {
        self.store.plan("Town", "rain").unwrap()
    }

    /// What's kept, without the line that says when.
    fn kept(&self) -> Vec<String> {
        let all = self.store.earlier("Town", "rain");
        assert!(all.iter().enumerate().all(|(at, it)| it.number as usize == at + 1));
        all.iter().map(|it| it.text.split_once("\n\n").unwrap().1.to_string()).collect()
    }
}

fn next(version: &str) -> String {
    PLAN.replace("0.4", version)
}

#[test]
fn a_new_version_keeps_what_you_said_about_the_old_one() {
    let town = Town::new();
    town.answer("lamps", Verdict::Done, "");
    let bench = town.wrong("bench", "It's in the wall");
    town.answer("heavy", Verdict::Done, "A bit");
    let dog = Note { text: "The dog is gone".into(), plan: "rain".into(), step: "look up".into(), ..Note::default() };
    let dog = town.store.create("Town", &dog, Local::now()).unwrap();
    town.send(&next("0.5"));
    let page = |id: &str| page_of(&town.store.folder("Town", id).unwrap());
    let first = format!(
        "Walk:\n- Done: The lamps come on [id: lamps]\n- Wrong: The bench [id: bench] [note: {bench}]\n  \"It's in the wall\"\n  {}\n\n\
         Questions:\n- Is it too heavy? [id: heavy]\n  My answer: A bit\n\nAlso noted on the way, separate from the steps:\n\
         - \"The dog is gone\", made at \"Look up\"\n  {}\n\n\
         Not answered: 1 step.\n",
        page(&bench),
        page(&dog.id)
    );
    assert_eq!(town.kept(), std::slice::from_ref(&first));
    let about = town.store.earlier("Town", "rain").remove(0).about().to_string();
    assert!(about.starts_with("\"Rain\" for 0.4, until 20") && !about.contains('\n'), "{about}");
    // The plan goes on with the same ticks.
    assert_eq!(town.plan().answers.len(), 3);

    // Nothing was tested in this one, so there's nothing to keep of it.
    town.send(&next("0.6"));
    assert_eq!(town.kept(), std::slice::from_ref(&first));
    // And of the one after that, only what's new.
    town.answer("look up", Verdict::Skipped, "");
    town.send(&next("0.7"));
    assert_eq!(town.kept(), [first, "Walk:\n- Skipped: Look up\n\nAnswered before this: 3 steps.\n".into()]);
}

#[test]
fn the_same_version_only_ends_when_something_you_answered_changes() {
    let town = Town::new();
    town.answer("lamps", Verdict::Done, "");
    town.answer("look up", Verdict::Done, "");
    // Sent again as it was, with another step, and with other words where you've said nothing.
    for same in [PLAN.into(), format!("{PLAN}- Too loud?\n"), PLAN.replace("The bench", "The old bench")] {
        town.send(&same);
        assert_eq!(town.kept().len(), 0, "{same}");
    }
    for (times, change) in [
        ("The lamps come on", "Every lamp comes on"),
        ("- Look up\n", ""),
        ("[id: lamps]", "[id: lamps] [again: they're brighter]"),
    ]
    .into_iter()
    .enumerate()
    {
        let town = Town::new();
        town.answer("lamps", Verdict::Done, "");
        town.answer("look up", Verdict::Done, "");
        town.send(&PLAN.replace(change.0, change.1));
        let lines = "Walk:\n- Done: The lamps come on [id: lamps]\n- Done: Look up\n\nNot answered: 2 steps.\n";
        assert_eq!(town.kept(), [lines], "{times}");
    }
}

#[test]
fn changing_single_steps_keeps_it_too() {
    let town = Town::new();
    town.answer("lamps", Verdict::Done, "");
    let change = |change: serde_json::Value| {
        let changes = [serde_json::from_value(change).unwrap()];
        town.store.change_plan("Town", "rain", &changes, true).unwrap();
    };
    change(serde_json::json!({ "action": "remove", "id": "bench" }));
    assert_eq!(town.kept().len(), 0);
    change(serde_json::json!({ "action": "remove", "id": "lamps" }));
    assert_eq!(town.kept(), ["Walk:\n- Done: The lamps come on [id: lamps]\n\nNot answered: 2 steps.\n"]);
    town.answer("look up", Verdict::Done, "");
    change(serde_json::json!({ "action": "version", "version": "0.5" }));
    assert_eq!(town.kept().len(), 2);
}

#[test]
fn everything_you_said_until_then_is_in_it() {
    let town = Town::new();
    let id = town.wrong("lamps", "One stays dark");
    // The agent fixes it, and you test it again before the plan changes.
    let check = |fix: &str| {
        town.store.change("Town", &id, |note| (note.status, note.fix) = (Status::Check, fix.into())).unwrap();
    };
    check("A new bulb");
    town.answer("lamps", Verdict::Wrong, "Still dark");
    check("Two new bulbs");
    town.send(&next("0.5"));
    let kept = town.kept().remove(0);
    let lines = "  \"Still dark\"\n";
    assert!(kept.contains(lines) && kept.contains("\n  Before that: Wrong: \"One stays dark\"\n"), "{kept}");
    // It's still to test, and what you say then is a new time.
    assert!(!town.plan().answers.contains_key("lamps"));
    town.answer("lamps", Verdict::Done, "");
    town.send(&next("0.6"));
    let kept = town.kept().remove(1);
    assert!(kept.contains("- Done: The lamps come on") && !kept.contains("Before that"), "{kept}");
}

#[test]
fn a_note_you_closed_somewhere_else_still_says_what_was_wrong() {
    let town = Town::new();
    let id = town.wrong("bench", "It's in the wall");
    town.store.change("Town", &id, |note| (note.status, note.fix) = (Status::Check, "Moved it".into())).unwrap();
    town.store.close("Town", &id).unwrap();
    town.send(&next("0.5"));
    let lines = format!("- Done: The bench [id: bench] [note: {id}]\n  Before that: Wrong: \"It's in the wall\"\n");
    assert!(town.kept()[0].contains(&lines), "{:?}", town.kept());
}

#[test]
fn answers_that_were_lost_before_this_are_kept_with_the_next_change() {
    let town = Town::new();
    town.answer("heavy", Verdict::Done, "A bit");
    town.answer("look up", Verdict::Done, "");
    // As an agent does it that writes the file by itself, and as Dogear did.
    let file = town.plan().file;
    std::fs::write(&file, "# Rain\nBranch: rain\n\n- The bench\n").unwrap();
    town.send("# Rain\nBranch: rain\nVersion: 0.5\n\n- The bench\n");
    let lines = "At steps that weren't in the plan any more:\n- heavy: My answer: A bit\n- look up: Done\n\nNot answered: 1 step.\n";
    assert_eq!(town.kept(), [lines]);
    town.send("# Rain\nBranch: rain\nVersion: 0.6\n\n- The bench\n");
    assert_eq!(town.kept().len(), 1);
}

#[test]
fn answers_from_before_dogear_kept_them_are_read_as_they_were() {
    let old: Answer = serde_json::from_str(r#"{ "verdict": "done" }"#).unwrap();
    assert!(!old.kept);
    assert_eq!(serde_json::to_string(&old).unwrap(), r#"{"verdict":"done","text":""}"#.replace(r#","text":"""#, ""));
}
