//! How a test plan went that everyone tested for themselves, in words for the agent: at every step what each of you says, and
//! whose answer counts where you don't agree.

use std::collections::BTreeMap;

use crate::plan::{Kind, Section, Step};
use crate::plan_answers::{Answer, Verdict};
use crate::plan_each::Other;
use crate::plan_results::{about, indented, note_of};
use crate::plans::ListedPlan;
use crate::store::Listed;

const ME: &str = "Me";

/// "Me, Ana and Tom"
fn listed(names: &[&str], word: &str) -> String {
    match names {
        [first @ .., last] if !first.is_empty() => format!("{} {word} {last}", first.join(", ")),
        _ => names.concat(),
    }
}

/// The others' answers, each with its step.
pub(crate) fn said_by<'a>(plan: &'a ListedPlan, other: &'a Other) -> impl Iterator<Item = (&'a Step, &'a Answer)> {
    plan.plan.steps().filter_map(|step| Some((step, other.answers.get(&step.key)?)))
}

/// Who tests it, and who isn't finished.
pub(crate) fn tested_by(plan: &ListedPlan) -> String {
    let others = plan.others().iter().filter(|other| other.asked || !other.answers.is_empty());
    let names: Vec<_> = others.clone().map(|other| other.who.name.as_str()).chain(["me"]).collect();
    let mut words =
        format!("Everyone tests this plan, and each of us answers every step: {}.\n", listed(&names, "and"));
    let mine = plan.each.iter().filter(|each| each.asked).map(|_| ("I", plan.left(), plan.once_each().count()));
    let theirs = others.filter(|other| other.asked).map(|other| (other.who.name.as_str(), other.left, other.of));
    for (name, left, of) in theirs.chain(mine).filter(|(_, left, _)| *left > 0) {
        let have = if name == "I" { "have" } else { "has" };
        let steps = if left == 1 { "1 step".into() } else { format!("{left} steps") };
        words += &format!("{name} {have} {steps} of {of} left.\n");
    }
    words
}

/// A section, with a line for each person at a step. Where everyone says that it's done, or nobody has begun, it's one line.
pub(crate) fn section(
    plan: &ListedPlan,
    section: &Section,
    notes: &[Listed],
    made: &[&Listed],
    runs: &BTreeMap<String, String>,
) -> String {
    let has_answer = |step: &Step| plan.others().iter().any(|other| other.answers.contains_key(&step.key));
    let steps: Vec<_> = section.steps.iter().filter(|step| plan.counts(step) || has_answer(step)).collect();
    if steps.is_empty() {
        return String::new();
    }
    let name = if section.name.is_empty() { "Steps" } else { &section.name };
    let mut words = format!("\n{name}:");
    for step in steps {
        let mut what = step.in_words(", ");
        if step.of > 1 {
            what += &format!(" [note: {}]", step.note);
        }
        words += &format!("\n- {}", at(plan, step, &what, notes, made));
        if let Some(how) = runs.get(&step.key) {
            words += &format!("\n  {}", indented(how));
        }
    }
    words + "\n"
}

fn at(plan: &ListedPlan, step: &Step, what: &str, notes: &[Listed], made: &[&Listed]) -> String {
    let yours = plan.each.iter().filter(|each| each.asked || plan.answers.contains_key(&step.key));
    let yours = yours.map(|_| (ME, plan.answers.get(&step.key)));
    let asked = plan.others().iter().filter(|other| other.asked || other.answers.contains_key(&step.key));
    let all: Vec<_> = yours.chain(asked.map(|other| (other.who.name.as_str(), other.answers.get(&step.key)))).collect();
    if all.iter().all(|(_, answer)| answer.is_none()) {
        return format!("Not yet: {what}");
    }
    let is_done = |answer: &Answer| answer.verdict == Verdict::Done && answer.text.is_empty();
    if all.iter().all(|(_, answer)| answer.is_some_and(is_done)) {
        return format!("Done, say all of us: {what}");
    }
    let mut words = what.to_string();
    for (name, answer) in all {
        let how = answer.map_or("not yet".into(), |answer| in_words(step, answer, notes, made));
        words += &format!("\n  {name}: {how}");
    }
    words + &whose(plan, step)
}

fn in_words(step: &Step, answer: &Answer, notes: &[Listed], made: &[&Listed]) -> String {
    let text = indented(&indented(&answer.text));
    match (step.kind, answer.verdict) {
        (_, Verdict::Skipped) => "skipped".into(),
        (_, Verdict::Done) if text.is_empty() => "done".into(),
        (Kind::Step, Verdict::Done) if !step.asks.is_empty() => format!("done. {} {text}.", step.asks),
        (_, Verdict::Done) => text,
        (_, Verdict::Wrong) => {
            let known = if answer.told { " (told you before)" } else { "" };
            let note = note_of(step, answer, notes, made);
            let page = note.map(|it| format!("\n    {}", about(it, &answer.text, "\n    ")));
            format!("wrong{known}. \"{text}\"{}", page.unwrap_or_default())
        }
    }
}

/// Whose answer counts, if they don't agree.
fn whose(plan: &ListedPlan, step: &Step) -> String {
    let Some(each) = plan.each.as_ref().filter(|each| each.apart.contains(&step.key)) else { return String::new() };
    let Some(chosen) = each.chosen.get(&step.key) else {
        return "\n  We don't agree, and haven't chosen whose answer counts.".into();
    };
    let other = plan.others().iter().find(|other| other.who.number == chosen.person);
    let whose = other.map_or("my".into(), |other| format!("{}'s", other.who.name));
    format!("\n  We don't agree, and {whose} answer counts.")
}
