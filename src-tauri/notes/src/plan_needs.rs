//! When your coding agent has to hear something about a test plan by itself: you're at a stop, a command failed, a test run
//! has ended, or you're at the end. An AI can wait for that (mcp/waits.rs), and hears each thing once.

use std::collections::BTreeSet;

use crate::plan::{Kind, Step};
use crate::plan_answers::Verdict;
use crate::plans::ListedPlan;
use crate::run_words;
use crate::runs::{Run, State, commands, run_of};
use crate::store::Store;
use crate::test_run::TestRun;
use crate::test_run_words;
use crate::who::Who;

/// What an AI was told about a plan: which steps had an answer, and what it heard of.
pub(crate) type Known = BTreeSet<String>;

const FINISHED: &str = "finished";
const ENDED: &str = "ended";

/// Something about a step, for this build. The step can have had another key when the AI was told.
struct Fact<'a>(&'static str, &'a Step);

impl Fact<'_> {
    fn as_known(&self, key: &str) -> String {
        format!("{} {key} {}", self.0, self.1.again).trim_end().to_string()
    }

    fn is_in(&self, known: &Known) -> bool {
        [&self.1.key].into_iter().chain(&self.1.was).any(|key| known.contains(&self.as_known(key)))
    }
}

/// A number starts over if the plan was deleted, so the time is there too.
fn failure(run: &Run) -> String {
    format!("failed {} {}", run.number, run.at)
}

/// A test run that has ended. None while it goes on.
pub(crate) fn ran(run: &TestRun) -> Option<String> {
    (!run.is_going()).then(|| format!("ran {}", run.at))
}

impl ListedPlan {
    /// The stop you've come to. Only looking at one that's further on doesn't count.
    pub(crate) fn at_stop(&self) -> Option<&Step> {
        if self.ended || !self.begun {
            return None;
        }
        let at = self.steps().position(|step| step.key == self.on)?;
        let step = self.steps().nth(at).filter(|step| step.kind == Kind::Stop && !self.is_answered(step))?;
        self.steps().take(at).last().is_none_or(|before| self.is_answered(before)).then_some(step)
    }

    /// There's nothing left in it to wait for.
    pub(crate) fn is_over(&self) -> bool {
        self.ended || self.archived || self.is_finished()
    }

    /// The others who are at a stop, if everyone tests the plan. Each with the step.
    pub(crate) fn stops_of_others(&self, who: &Who) -> Vec<(String, Step)> {
        let at = |other| self.seen_by(other, who).at_stop().cloned();
        self.others().iter().filter_map(|other| Some((other.who.name.clone(), at(other)?))).collect()
    }

    fn answered(&self) -> impl Iterator<Item = Fact<'_>> {
        self.steps().filter(|step| self.answers.contains_key(&step.key)).map(|step| Fact("answered", step))
    }
}

/// The commands that failed, each with its step, at the steps you haven't ticked off since.
fn failures<'a>(plan: &'a ListedPlan, runs: &'a [Run]) -> impl Iterator<Item = (&'a Step, &'a Run)> {
    let is_done = |step: &Step| plan.answers.get(&step.key).is_some_and(|answer| answer.verdict == Verdict::Done);
    let of_step =
        move |step: &'a Step| commands(step).filter_map(move |command| Some((step, run_of(runs, step, command)?)));
    let is_left = move |step: &&Step| !plan.for_each_note(step).all(is_done);
    plan.once_each().filter(is_left).flat_map(of_step).filter(|(_, run)| run.state == State::Failed)
}

impl Store {
    /// All there is to know about a plan now.
    pub(crate) fn known_now(&self, plan: &ListedPlan) -> Known {
        let runs = self.runs(&plan.project, &plan.name);
        let stop = plan.at_stop().map(|step| Fact("stop", step));
        let steps = plan.answered().chain(stop).map(|fact| fact.as_known(&fact.1.key));
        let over = [(ENDED, plan.ended), (FINISHED, plan.is_finished())].into_iter().filter(|(_, is_so)| *is_so);
        let theirs = theirs(plan, &self.who(&plan.project)).into_iter().map(|(fact, _)| fact);
        steps
            .chain(theirs)
            .chain(over.map(|(word, _)| word.into()))
            .chain(failures(plan, &runs).map(|(_, run)| failure(run)))
            .chain(plan.run.as_ref().and_then(ran))
            .collect()
    }

    /// What an AI that only knows this much has to hear, in words. Empty if you don't need it.
    pub(crate) fn needs(&self, plan: &ListedPlan, known: &Known) -> Vec<String> {
        if !plan.unreadable.is_empty() || plan.archived {
            return Vec::new();
        }
        let runs = self.runs(&plan.project, &plan.name);
        let mut words: Vec<_> = failures(plan, &runs)
            .filter(|(_, run)| !known.contains(&failure(run)))
            .map(|(step, run)| {
                let file = self.printed_file(&plan.project, &plan.name, run.number).unwrap_or_default();
                format!("A command failed at \"{}\".\n{}", step.in_words(", "), run_words::in_words(run, &file))
            })
            .collect();
        if let Some(run) = plan.run.as_ref().filter(|run| ran(run).is_some_and(|ran| !known.contains(&ran))) {
            let how = test_run_words::in_short(plan, run);
            words.push(format!(
                "The test run that Dogear did by itself has ended. {how} `read_run` has all of it, with the films."
            ));
        }
        // You can come to the same stop again, or to the end, after your agent added something before it.
        let theirs = theirs(plan, &self.who(&plan.project));
        let theirs: Vec<_> = theirs.into_iter().filter(|(fact, _)| !known.contains(fact)).collect();
        let went_on = !theirs.is_empty() || plan.answered().any(|fact| !fact.is_in(known));
        let is_new = |word: &str| went_on || !known.contains(word);
        if let Some(stop) = plan.at_stop().filter(|step| went_on || !Fact("stop", step).is_in(known)) {
            words.push(format!("They're at a stop: \"{}\"{}", stop.in_words(", "), because(plan, stop)));
        } else if plan.ended && is_new(ENDED) {
            words.push("They ended the plan themselves.".into());
        } else if !plan.ended && plan.is_finished() && is_new(FINISHED) {
            let is_wrong = |step: &Step| plan.is_wrong(&step.key);
            let wrong = plan.once_each().filter(|step| plan.for_each_note(step).any(is_wrong)).count();
            let how = match wrong {
                0 => "They've finished the plan.".into(),
                1 => "They've finished the plan. Something was wrong at 1 step.".into(),
                many => format!("They've finished the plan. Something was wrong at {many} steps."),
            };
            let is_left = |step: &Step| plan.is_for_another(step) && plan.is_needed(step) && !plan.is_answered(step);
            let is_left = plan.plan.steps().any(is_left);
            words.push(how + if is_left { " What's left is for whoever does git." } else { "" });
        }
        words.extend(theirs.into_iter().filter_map(|(_, words)| words));
        words
    }
}

/// What the others did, if everyone tests the plan, each with what to say about it if there's anything.
fn theirs(plan: &ListedPlan, who: &Who) -> Vec<(String, Option<String>)> {
    let answered = plan.others().iter().flat_map(|other| {
        other.answers.keys().map(|key| (format!("answered by {} {key}", other.who.number), None)).collect::<Vec<_>>()
    });
    let stops = plan.stops_of_others(who).into_iter().map(|(name, step)| {
        let words = format!("{name} is at a stop: \"{}\"", step.in_words(", "));
        (format!("stop of {name} {}", step.key), Some(words))
    });
    answered.chain(stops).collect()
}

/// The answer that led to this step, if one did.
fn because(plan: &ListedPlan, step: &Step) -> String {
    let asks = step.only.as_ref().and_then(|only| Some((plan.plan.steps().find(|it| it.key == only.step)?, only.yes)));
    asks.map(|(asks, yes)| {
        format!(
            "\nThey answered \"{}\" with {}, at \"{}\".",
            asks.asks,
            if yes { "Yes" } else { "No" },
            asks.in_words(", ")
        )
    })
    .unwrap_or_default()
}

#[cfg(test)]
#[path = "plan_needs_tests.rs"]
mod tests;
