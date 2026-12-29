//! Steps that depend on how another one went. A step can end with a question that Yes or No answers (`Ask:`), and the steps
//! after it can be for one of the two answers (`If yes:` and `If no:`). Only the ones for your answer count.

use serde::Serialize;

use crate::plan::{Kind, Plan, Section, Step};
use crate::plan_answers::Verdict;
use crate::plan_check::Mistake;
use crate::plans::ListedPlan;

/// The answer that a step is for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Only {
    /// The key of the step that asks.
    pub step: String,
    pub yes: bool,
}

/// What you answer, as it's kept.
const YES: &str = "Yes";
const NO: &str = "No";

/// "If no: Build it by hand" is only for a No, and gives what's after the colon.
pub(crate) fn only_if(words: &str) -> Option<(bool, &str)> {
    let (when, rest) = words.split_once(':')?;
    let yes = match when.trim().to_lowercase().as_str() {
        "if yes" | "if so" => true,
        "if no" | "if not" => false,
        _ => return None,
    };
    Some((yes, rest.trim_start()))
}

/// Finds which step each of these depends on: the last one before it in its section that asks something. One without any is
/// a step like the others, with all its words. Gives where both are among the plan's steps.
pub(crate) fn find(plan: &mut Plan) -> Vec<(usize, usize)> {
    let (mut found, mut at) = (Vec::new(), 0);
    for section in &mut plan.sections {
        let mut asks = None;
        for step in &mut section.steps {
            match (step.when, asks) {
                (Some(_), Some(asks)) => found.push((at, asks)),
                (Some(yes), None) => step.text = format!("If {}: {}", if yes { "yes" } else { "no" }, step.text),
                (None, _) => {}
            }
            if !step.asks.is_empty() {
                asks = Some(at);
            }
            at += 1;
        }
    }
    found
}

/// Now that every step has its key.
pub(crate) fn tie(plan: &mut Plan, found: &[(usize, usize)]) {
    let keys: Vec<_> = plan.steps().map(|step| step.key.clone()).collect();
    let mut steps: Vec<_> = plan.sections.iter_mut().flat_map(|section| &mut section.steps).collect();
    for (at, asks) in found {
        let step = &mut steps[*at];
        step.only = step.when.map(|yes| Only { step: keys[*asks].clone(), yes });
    }
}

impl Step {
    /// What you said is an answer to it: a step that asks something needs a Yes or a No, unless something was wrong.
    pub(crate) fn is_answered_by(&self, verdict: Verdict, text: &str) -> bool {
        self.asks.is_empty() || verdict != Verdict::Done || yes_or_no(text).is_some()
    }
}

fn yes_or_no(text: &str) -> Option<bool> {
    [(YES, true), (NO, false)].into_iter().find(|(word, _)| text.trim().eq_ignore_ascii_case(word)).map(|(_, yes)| yes)
}

impl ListedPlan {
    /// The step is for you to do.
    pub fn counts(&self, step: &Step) -> bool {
        self.is_needed(step) && !self.is_for_another(step)
    }

    /// It's for whoever does git, and that isn't you. You can still see it, and go on without it.
    pub(crate) fn is_for_another(&self, step: &Step) -> bool {
        step.git && !self.for_git.is_empty()
    }

    /// It's for every answer, or for the one you gave.
    pub(crate) fn is_needed(&self, step: &Step) -> bool {
        let Some(only) = &step.only else { return true };
        let said = self.answers.get(&only.step).filter(|said| said.verdict == Verdict::Done);
        let asks = self.plan.steps().find(|step| step.key == only.step);
        said.and_then(|said| yes_or_no(&said.text)) == Some(only.yes) && asks.is_some_and(|asks| self.is_needed(asks))
    }

    /// The steps that count. The others may still, or never will.
    pub fn steps(&self) -> impl DoubleEndedIterator<Item = &Step> {
        self.plan.steps().filter(|step| self.counts(step))
    }

    /// The same, of one section.
    pub(crate) fn steps_in<'a>(&'a self, section: &'a Section) -> Vec<&'a Step> {
        section.steps.iter().filter(|step| self.counts(step)).collect()
    }
}

pub(crate) const NOTHING_ASKS: &str =
    "There's no step with an `Ask:` before this one in its section, so nothing decides whether it's needed.";

/// The steps that nobody touched, and that would be for the answer to another question than before. `old` is the plan
/// before, and `touched` says whether a step in the new one was changed. One that was put there instead of the step that
/// asked is fine.
pub(crate) fn strayed(old: &Plan, new: &Plan, touched: impl Fn(&Step) -> bool) -> Vec<Mistake> {
    let asks = |plan: &Plan, step: &Step| {
        let only = step.only.as_ref()?;
        plan.steps().find(|it| it.key == only.step).cloned()
    };
    let strayed = |step: &Step| {
        let was = asks(old, old.steps().find(|it| it.is_same(step))?)?;
        let now = asks(new, step)?;
        let still_asks = new.steps().any(|it| it.is_same(&was) && !it.asks.is_empty());
        let words = format!(
            "This step is for an answer to \"{}\", and it would be for the answer to \"{}\". Put the step with that question \
             after this one, or change this one too.",
            was.asks, now.asks
        );
        (!was.is_same(&now) && (still_asks || !touched(&now))).then_some(Mistake { line: step.lines.start + 1, words })
    };
    new.steps().filter(|step| !touched(step)).filter_map(strayed).collect()
}

/// What's wrong with the steps that depend on another.
pub(crate) fn mistakes(plan: &Plan) -> Vec<Mistake> {
    plan.steps().filter_map(|step| Some(Mistake { line: step.lines.start + 1, words: mistake(step)?.into() })).collect()
}

fn mistake(step: &Step) -> Option<&'static str> {
    if step.when.is_some() {
        return step.only.is_none().then_some(NOTHING_ASKS);
    }
    let words = step.text.to_lowercase();
    // "If you could change one thing, what is it?" is fine as a question.
    (step.kind == Kind::Step && (words.starts_with("if ") || words.starts_with("only if "))).then_some(
        "This step is only for some cases. Put `Ask:` with a yes or no question under the step before it that decides, and \
         start this one with `If yes:` or `If no:`. Then the person only sees it as theirs to do when it is.",
    )
}

/// A step with an "if" further on in its words, that nobody has answered: Dogear can't leave a part of a step out.
pub(crate) fn has_an_if(step: &Step) -> bool {
    let words = step.text.to_lowercase();
    step.asks.is_empty()
        && step.kind != Kind::Ask
        && [". if ", "; if ", ", if not", ", otherwise "].iter().any(|it| words.contains(it))
}

#[cfg(test)]
#[path = "plan_ways_tests.rs"]
mod tests;
