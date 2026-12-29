//! Changes to a plan's title and texts, and to steps for one answer.

use chrono::Local;

use super::tests::{Town, add_after, add_to, change, remove, replace, version};
use super::*;
use crate::note::Note;
use crate::plan_said::Wrong;

const PLAN: &str = "# The harbour, part 2 of 5\nBranch: feature/harbour\n\nThe boats have lights.\nLook at the water, too.\n\n\
                    ## Build\n- Pull and build [id: build]\n  Ask: Did it work?\n- If no: Build it by hand [id: by-hand]\n- Start it\n\n\
                    ## At night\n\n- The boats have lights [id: boats]\n\nThat's all of it.\n";

fn title(title: &str) -> Change {
    Change { title: title.into(), ..change(Action::Title) }
}

fn text(section: &str, text: &str) -> Change {
    Change { section: section.into(), text: text.into(), ..change(Action::Text) }
}

/// Everything you did in it.
fn yours(town: &Town) -> (String, usize, String) {
    let plan = town.plan();
    (plan.name, plan.answers.len(), plan.answers["boats"].note.clone())
}

#[test]
fn the_title_and_the_texts_change_and_everything_else_stays() {
    let town = Town::with(PLAN);
    town.answer("start it");
    town.say("build", "Yes");
    let note = Note { text: "Too dark".into(), ..Note::default() };
    let Wrong::New(note) = town.store.wrong_at("Town", &town.plan().name, "boats", &note, Local::now()).unwrap() else {
        panic!("it checks no note")
    };
    let before = yours(&town);
    assert_eq!((before.1, before.2.as_str()), (3, note.id.as_str()));

    town.change(&[
        title("The sea at night"),
        text("", "The boats have lanterns now.\n\nWalk along the water."),
        text("at night", "Wait until it's dark."),
        text("Build", "It takes a minute."),
        version("0.5.1"),
    ])
    .unwrap();
    assert_eq!(
        town.text(),
        "# The sea at night\nBranch: feature/harbour\nVersion: 0.5.1\n\nThe boats have lanterns now.\n\nWalk along the water.\n\n\
         ## Build\nIt takes a minute.\n\n- Pull and build [id: build]\n  Ask: Did it work?\n- If no: Build it by hand [id: by-hand]\n\
         - Start it\n\n## At night\nWait until it's dark.\n\n- The boats have lights [id: boats]\n\n"
    );
    assert_eq!(yours(&town), before);
    let plan = town.plan().plan;
    assert_eq!((plan.title.as_str(), plan.version.as_str()), ("The sea at night", "0.5.1"));
    let about: Vec<_> = plan.sections.iter().map(|section| section.about.as_str()).collect();
    assert_eq!(
        about,
        ["The boats have lanterns now.\nWalk along the water.", "It takes a minute.", "Wait until it's dark."]
    );
}

#[test]
fn a_plan_without_a_title_or_a_text_can_get_one() {
    let town = Town::with("- Look\n- Walk\n");
    town.answer("look");
    town.change(&[text("Steps", "It's dark now."), title("The well")]).unwrap();
    assert_eq!(town.text(), "# The well\nIt's dark now.\n\n- Look\n- Walk\n");
    town.change(&[text("", "It's light now.")]).unwrap();
    assert_eq!(town.text(), "# The well\nIt's light now.\n\n- Look\n- Walk\n");
    let plan = town.plan();
    assert_eq!((plan.plan.title.as_str(), plan.answers.len()), ("The well", 1));
}

#[test]
fn a_text_that_would_be_something_else_is_refused() {
    let town = Town::with(PLAN);
    for (change, words) in [
        (title(" "), "new title in `title`"),
        (title("One\nTwo"), "on one line"),
        (text("", ""), "new text in `text`"),
        (text("The well", "It's deep."), "no section called \"The well\""),
        (text("", "- Look"), "in plain sentences"),
        (text("", "## Look"), "in plain sentences"),
        (text("", "Look.\nBranch: other"), "in plain sentences"),
        // Right over a list, these would be a heading.
        (text("Build", "It takes a minute"), "full stop"),
        (text("Build", "Go there with `go 1 2`."), "line 1: The person never sees where a command goes"),
    ] {
        let why = town.refused(&[change]);
        assert!(why.contains(words), "{words}\n\n{why}");
    }
}

#[test]
fn a_step_for_one_answer_can_be_added_and_replaced() {
    let town = Town::with(PLAN);
    town.say("build", "No");
    town.answer("by-hand");
    let keys = town
        .change(&[
            add_after("by-hand", "- If no: Stop: Tell me what it says [id: says]"),
            add_after("build", "- If yes: Commit it [id: commit]\n  Commit: feature/harbour"),
            replace("by-hand", "- If no: Build it in the editor"),
        ])
        .unwrap();
    assert_eq!(keys, [["says"], ["commit"], ["by-hand"]]);
    assert!(
        town.text().contains(
            "\n  Ask: Did it work?\n- If yes: Commit it [id: commit]\n  Commit: feature/harbour\n\
             - If no: Build it in the editor [id: by-hand]\n- If no: Stop: Tell me what it says [id: says]\n- Start it\n"
        ),
        "{}",
        town.text()
    );
    let plan = town.plan();
    let only: Vec<_> =
        plan.plan.steps().filter_map(|step| Some((step.key.as_str(), step.only.as_ref()?.yes))).collect();
    assert_eq!(only, [("commit", true), ("by-hand", false), ("says", false)]);
    assert!(plan.answers.contains_key("by-hand") && plan.steps().all(|step| step.key != "commit"));
}

#[test]
fn a_step_for_one_answer_that_has_no_id_keeps_its_answer() {
    let town = Town::with("- Build\n  Ask: Did it work?\n- If yes: Look at it\n- Walk\n");
    town.say("build", "Yes");
    town.answer("look at it");
    // By its words in the plan, or as the results say them.
    town.change(&[replace("If yes: Look at it", "- If yes: Look at it\n  See: Light")]).unwrap();
    assert!(town.text().contains("- If yes: Look at it\n  See: Light\n"), "{}", town.text());
    town.change(&[replace("look at it", "- If yes: See it")]).unwrap();
    assert!(town.text().contains("- If yes: See it [id: look at it]\n"), "{}", town.text());
    assert!(town.plan().answers.contains_key("look at it"));
}

#[test]
fn a_step_for_one_answer_needs_a_question_before_it() {
    let town = Town::with(PLAN);
    let asks = "There's no step with an `Ask:` before this one";
    let why = town.refused(&[add_after("boats", "- If yes: Look again [id: again]")]);
    assert!(why.contains(&format!("- Change 1, line 1: {asks}")), "{why}");
    let why = town.refused(&[replace("boats", "- If yes: Look again")]);
    assert!(why.contains(&format!("- Change 1, line 1: {asks}")), "{why}");
    // The question goes, and the step for its answer is still there.
    for change in [remove("build"), replace("build", "- Pull and build")] {
        let why = town.refused(&[change]);
        assert!(
            why.contains("At \"- If no: Build it by hand [id: by-hand]\" in the plan: ") && why.contains(asks),
            "{why}"
        );
    }
    // In the same call, whichever comes first.
    town.change(&[
        add_to("At night", "- If no: Look again [id: again]"),
        replace("boats", "- Look at the boats\n  Ask: Are they lit?"),
    ])
    .unwrap();
    town.change(&[remove("build"), remove("by-hand")]).unwrap();
}

#[test]
fn a_new_question_doesnt_take_another_ones_steps() {
    let town = Town::with(PLAN);
    let new = "- Look at the log [id: log]\n  Ask: Is it empty?";
    let why = town.refused(&[add_after("build", new)]);
    assert!(
        why.contains("for an answer to \"Did it work?\", and it would be for the answer to \"Is it empty?\""),
        "{why}"
    );
    town.change(&[add_after("by-hand", new), add_after("log", "- If no: Send it [id: send]")]).unwrap();
    // The later question goes, and its step would be for the first one's answer.
    let why = town.refused(&[remove("log")]);
    assert!(why.contains("At \"- If no: Send it [id: send]\""), "{why}");
    // Another one asks in its place.
    let other = "- Build with the new script [id: script]\n  Ask: Did that work?";
    town.change(&[add_after("build", other), remove("build")]).unwrap();
    let plan = town.plan().plan;
    let by_hand = plan.steps().find(|step| step.key == "by-hand").unwrap();
    assert_eq!(by_hand.only.as_ref().unwrap().step, "script");
}

#[test]
fn a_part_becomes_one_of_a_round_and_can_change_its_place() {
    let town = Town::with(PLAN);
    town.answer("start it");
    let round = |round: &str, order: Option<u32>| Change { round: round.into(), order, ..change(Action::Round) };
    let why = town.refused(&[round("The big build", None)]);
    assert!(why.contains("- Change 1, line 1: Say with `Order:`"), "{why}");
    assert!(town.refused(&[round("", Some(2))]).contains("Say with `Round:`"));
    assert!(town.refused(&[round("", None)]).contains("Write the round's name in `round`"));
    assert!(town.refused(&[round("The big build", Some(0))]).contains("Write only a number"));
    town.change(&[title("The harbour"), round("The big build", Some(2))]).unwrap();
    let head = "# The harbour\nBranch: feature/harbour\nRound: The big build\nOrder: 2\n\nThe boats have lights.\n";
    assert!(town.text().starts_with(head), "{}", town.text());
    town.change(&[round("", Some(12))]).unwrap();
    let plan = town.plan();
    assert_eq!((plan.plan.round.as_str(), plan.plan.order, plan.answers.len()), ("The big build", Some(12), 1));
}
