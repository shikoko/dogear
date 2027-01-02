//! How a test case went, each time it was tested. It's tested as a part of a test plan (case_sets.rs), so your answers there
//! say it: wrong as soon as one step is, and fine once all of them are. Each time stays for good, and where the case stands
//! comes from the last one.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use chrono::{DateTime, FixedOffset, Local};
use serde::{Deserialize, Serialize};

use crate::cases::{Again, Kept};
use crate::error::Result;
use crate::note::{Status, nobody, person};
use crate::on_pc;
use crate::plan::{Section, Step};
use crate::plan_answers::{Answer, Verdict};
use crate::plans::ListedPlan;
use crate::store::Store;
use crate::who::known;

const IS_FIXED: &str = "What was wrong is fixed.";
const IS_TO_CHECK: &str = "What was wrong is ready to check.";

/// One time that it was tested.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tested {
    pub passed: bool,
    /// The app's version then. Empty if nobody knows.
    pub version: String,
    /// When, with the time zone.
    pub at: String,
    /// The plan that it was tested with.
    pub plan: String,
    /// Which time it was in that plan, as a step that was wrong is tested again there.
    pub turn: usize,
    /// Who tested it, by their number in a shared project (who.rs).
    #[serde(skip_serializing_if = "nobody", deserialize_with = "person")]
    pub by: u32,
    /// Every note you made at its steps.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub wrong: Vec<Wrong>,
    /// Why it was tested again, if somebody said so.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub why: String,
}

/// A step that was wrong, and what you said about it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wrong {
    pub step: String,
    pub text: String,
    /// The notes that say so.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

/// Where a test case stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// Something changed since, so nobody knows if it still works.
    Again,
    Failed,
    #[default]
    Never,
    Passed,
}

/// The last version in which it was fine, and when that was.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Worked {
    pub version: String,
    pub at: String,
}

fn when(at: &str) -> Option<DateTime<FixedOffset>> {
    DateTime::parse_from_rfc3339(at).ok()
}

pub(crate) fn by_when(one: &str, other: &str) -> Ordering {
    when(one).cmp(&when(other))
}

impl Kept {
    /// Why it has to be tested again, if nobody has since.
    pub(crate) fn asked_again(&self) -> Option<&Again> {
        let last = self.results.last();
        self.again.as_ref().filter(|again| last.is_none_or(|last| by_when(&again.at, &last.at).is_gt()))
    }

    /// Where it stands, and why it has to be tested again. `status` is a note's, or none if it's gone. Dogear deletes one some
    /// time after it's fixed.
    pub(crate) fn stands(&self, status: impl Fn(&str) -> Option<Status>) -> (State, String) {
        let why = self.asked_again().map(|again| again.why.clone());
        let Some(last) = self.results.last() else { return (State::Never, why.unwrap_or_default()) };
        if let Some(why) = why {
            return (State::Again, why);
        }
        if last.passed {
            return (State::Passed, String::new());
        }
        let notes: Vec<_> = last.wrong.iter().flat_map(|wrong| &wrong.notes).map(|id| status(id)).collect();
        let is_known = last.wrong.iter().all(|wrong| !wrong.notes.is_empty()) && !notes.is_empty();
        let is_over = |status: &Option<Status>| matches!(status, None | Some(Status::Check | Status::Fixed));
        if is_known && notes.iter().all(is_over) {
            let why = if notes.contains(&Some(Status::Check)) { IS_TO_CHECK } else { IS_FIXED };
            return (State::Again, why.into());
        }
        (State::Failed, String::new())
    }

    pub(crate) fn worked(&self) -> Option<Worked> {
        let last = self.results.iter().rfind(|it| it.passed)?;
        Some(Worked { version: last.version.clone(), at: last.at.clone() })
    }

    /// How it went in this plan now. None if that isn't known yet, also when you took back an answer. Earlier times stay as
    /// they are. False if it's as it was. `whose` is the person, in a plan that everyone tests.
    fn went(&mut self, plan: &str, whose: Option<u32>, turn: usize, now: Option<Tested>) -> bool {
        let is_its = |it: &Tested| it.plan == plan && whose.is_none_or(|whose| known(it.by) == known(whose));
        let before = self.results.len();
        let says = |it: &Tested| now.as_ref().is_some_and(|now| (now.passed, &now.wrong) == (it.passed, &it.wrong));
        if self.results.iter().any(|it| is_its(it) && it.turn == turn && says(it)) {
            // You took back what you said the last time, so it's as it was before that.
            self.results.retain(|it| !is_its(it) || it.turn <= turn);
        }
        let last = self.results.iter().rposition(is_its);
        // A step that was tested several times can have gone from the plan.
        let turn = turn.max(last.map_or(0, |at| self.results[at].turn));
        let Some(at) = last.filter(|at| self.results[*at].turn == turn) else {
            let why = self.asked_again().map(|again| again.why.clone()).unwrap_or_default();
            self.results.extend(now.map(|now| Tested { turn, why, ..now }));
            return self.results.len() != before;
        };
        let was = self.results.remove(at);
        let Some(mut now) = now else { return true };
        (now.turn, now.why) = (turn, was.why.clone());
        let is_same = now.passed == was.passed;
        if is_same {
            (now.at, now.version, now.by) = (was.at.clone(), was.version.clone(), was.by);
        }
        let is_other = now != was;
        // What it says now is newer than anything else, if it isn't the same.
        self.results.insert(if is_same { at } else { self.results.len() }, now);
        is_other || self.results.len() != before
    }
}

impl Section {
    /// Dogear made it of a test case. Each of its steps says so too, so nothing else can count as one.
    pub(crate) fn is_of_a_case(&self) -> bool {
        let start = format!("{}/", self.case);
        !self.case.is_empty() && !self.steps.is_empty() && self.steps.iter().all(|step| step.key.starts_with(&start))
    }
}

impl ListedPlan {
    /// What you said at a step last, also if it's open again. Then nothing is known but that.
    fn said_last(&self, step: &Step) -> Option<&Answer> {
        self.answers.get(&step.key).or_else(|| self.before.get(&step.key))
    }
}

/// How often you went back to a step of it that was open again.
fn turn_of(plan: &ListedPlan, section: &Section) -> usize {
    section.steps.iter().filter_map(|step| plan.said_last(step)).map(|said| said.before.len()).sum()
}

/// What your answers say about it. None while a step is open and nothing was wrong.
fn how_it_went(plan: &ListedPlan, section: &Section) -> Option<Tested> {
    let steps = plan.steps_in(section);
    let said: Vec<(_, Option<&Answer>)> = steps.iter().map(|step| (*step, plan.said_last(step))).collect();
    let answers = || said.iter().filter_map(|(step, said)| Some((*step, (*said)?)));
    let wrong = answers().filter(|(_, said)| said.verdict == Verdict::Wrong).map(|(step, said)| {
        let note = Some(&step.note).filter(|note| !note.is_empty() && said.its_notes().all(|id| id != *note));
        Wrong {
            step: step.in_words(", "),
            text: said.text.clone(),
            notes: said.its_notes().chain(note).cloned().collect(),
        }
    });
    let wrong: Vec<_> = wrong.collect();
    let is_done = said.iter().all(|(_, said)| said.is_some()) && answers().any(|(_, it)| it.verdict == Verdict::Done);
    let mut notes: Vec<String> = wrong.iter().flat_map(|it| it.notes.clone()).collect();
    for id in steps.iter().filter_map(|step| plan.noted.get(&step.key)).flatten() {
        if !notes.contains(id) {
            notes.push(id.clone());
        }
    }
    let by = answers().map(|(_, said)| said).max_by(|one, other| by_when(&one.at, &other.at)).map_or(0, |it| it.by);
    let passed = wrong.is_empty();
    (!passed || is_done).then(|| Tested { passed, by, notes, wrong, plan: plan.name.clone(), ..Tested::default() })
}

impl Store {
    /// Writes down how the test cases in this plan went, now that your answers have changed. Whoever calls this has the turn
    /// to change them.
    pub(crate) fn keep_results(&self, plan: &ListedPlan) -> Result<()> {
        if !plan.plan.sections.iter().any(Section::is_of_a_case) {
            return Ok(());
        }
        let plan = self.plan(&plan.project, &plan.name)?;
        let ran = || on_pc::all(self.root()).remove(&plan.project)?.ran.map(|ran| ran.version);
        let version = ran().filter(|version| !version.is_empty()).unwrap_or_else(|| plan.plan.version.clone());
        let whose = plan.each.is_some().then(|| self.who(&plan.project).me);
        for section in plan.plan.sections.iter().filter(|section| section.is_of_a_case()) {
            let at = Local::now().to_rfc3339();
            let now = how_it_went(&plan, section).map(|it| Tested { version: version.clone(), at, ..it });
            let turn = turn_of(&plan, section);
            // One that you deleted has nowhere to keep it.
            if self.case_file(&plan.project, &section.case).is_ok() {
                self.change_kept(&plan.project, &section.case, |kept| kept.went(&plan.name, whose, turn, now))?;
            }
        }
        Ok(())
    }

    /// The results as an AI, or the next version of a test case, finds them in a plan that it's made of.
    pub(crate) fn result_in(&self, plan: &ListedPlan, keys: &[String]) -> Option<Tested> {
        let steps: Vec<_> = plan.plan.steps().filter(|step| keys.contains(&step.key)).cloned().collect();
        let section = Section { steps, ..Section::default() };
        let went = how_it_went(plan, &section)?;
        let said: BTreeMap<_, _> = plan.answers.iter().filter(|(key, _)| keys.contains(key)).collect();
        let at = said.values().map(|said| &said.at).filter(|at| !at.is_empty()).max_by(|a, b| by_when(a, b));
        let at = at.cloned().or_else(|| plan.went.map(|went| DateTime::<Local>::from(went).to_rfc3339()));
        Some(Tested { version: plan.plan.version.clone(), at: at.unwrap_or_default(), ..went })
    }
}

#[cfg(test)]
#[path = "case_results_tests.rs"]
mod tests;
