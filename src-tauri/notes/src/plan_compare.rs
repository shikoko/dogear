//! A `Check:` line under a step of a test plan: a command for the app's own console, and the answer that it should give.
//! Dogear runs it in the app when you press it, and compares. That's only shown beside the step, and kept for the agent.
//! Whether the step is fine is still yours to say.

use std::collections::BTreeMap;

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::note::{nobody, person};
use crate::plan::{Plan, Step};
use crate::plan_answers::Answers;
use crate::plan_parts::What;
use crate::runs::was_at;
use crate::store::Store;
use crate::who::Who;

/// What the app answered, and whether it's what it should be.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Checked {
    /// The key of the step.
    pub step: String,
    pub command: String,
    pub should: String,
    pub said: String,
    pub right: bool,
    /// Why the step had to be tested again then. If it says something else now, this is about an older build.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub again: String,
    /// Who pressed it, by their number in a shared project (who.rs), and when.
    #[serde(skip_serializing_if = "nobody", deserialize_with = "person")]
    pub by: u32,
    pub at: String,
}

/// "`bag count bread`: 3" as the command and its answer.
pub(crate) fn check_in(words: &str) -> Option<(String, String)> {
    let (command, rest) = words.trim().strip_prefix('`')?.split_once('`')?;
    let should = rest.trim_start().strip_prefix([':', '='])?.trim();
    let bare = should.strip_prefix('`').and_then(|it| it.strip_suffix('`')).unwrap_or(should).trim();
    (!command.trim().is_empty() && !bare.is_empty()).then(|| (command.trim().to_string(), bare.to_string()))
}

/// Capital letters, the spaces between words and a full stop at the end make no difference, and 3 is the same as 3.0.
pub fn is_right(should: &str, said: &str) -> bool {
    let [should, said] = [should, said].map(|it| {
        let words = it.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
        words.strip_suffix('.').map(str::to_string).unwrap_or(words)
    });
    let number = |it: &str| it.parse::<f64>().ok().filter(|it| it.is_finite());
    match (number(&should), number(&said)) {
        (Some(should), Some(said)) => (should - said).abs() <= 1e-6 * should.abs().max(1.0),
        _ => should == said,
    }
}

impl Checked {
    /// It's one of the step's, as it's tested now.
    fn is_of(&self, step: &Step) -> bool {
        let is_its = |command: &str, should: &str| self.command == command && self.should == should;
        let its = step.parts.iter().filter(|part| part.what == What::Check);
        was_at(&self.step, step)
            && (step.again.is_empty() || self.again == step.again)
            && its.into_iter().any(|part| part.commands.iter().any(|command| is_its(command, &part.text)))
    }

    /// "Checked `bag count bread`: right, it said 3."
    pub(crate) fn in_words(&self, who: &Who) -> String {
        let by = who.other(self.by).map(|name| format!(" by {name}")).unwrap_or_default();
        let Checked { command, should, said, .. } = self;
        if self.right {
            format!("Checked{by}: `{command}` said {said}, which is right.")
        } else {
            format!("Checked{by}: `{command}` said {said}, and it should say {should}. That's wrong.")
        }
    }
}

/// What the app said at each step, by its key, in the order that you pressed them.
pub(crate) fn of_steps(plan: &Plan, all: &BTreeMap<String, Checked>) -> BTreeMap<String, Vec<Checked>> {
    if all.is_empty() {
        return BTreeMap::new();
    }
    let of = |step: &Step| all.values().filter(|it| it.is_of(step)).cloned().collect::<Vec<_>>();
    plan.steps().map(|step| (step.key.clone(), of(step))).filter(|(_, checked)| !checked.is_empty()).collect()
}

impl Answers {
    /// Takes out what was checked at these steps, each with the step's key in the plan it goes to.
    pub(crate) fn take_checked(&mut self, steps: &[(Step, String)]) -> BTreeMap<String, Checked> {
        let to = |it: &Checked| steps.iter().find(|(step, _)| was_at(&it.step, step)).map(|(_, key)| key.clone());
        let gone: Vec<_> = self.checked.extract_if(.., |_, it| to(it).is_some()).collect();
        gone.into_iter().map(|(name, it)| (name, Checked { step: to(&it).unwrap_or_default(), ..it })).collect()
    }
}

impl Store {
    /// Keeps what the app said to a step's `Check:`, in the place of what it said before. Gives whether it's right.
    pub fn keep_checked(
        &self,
        project: &str,
        name: &str,
        (step, command, should): (&str, &str, &str),
        said: &str,
        now: DateTime<Local>,
    ) -> Result<bool> {
        let right = is_right(should, said);
        let plan = self.plan(project, name)?;
        // The agent can have taken the step out meanwhile.
        let Some(step) = plan.step(step) else { return Ok(right) };
        let (again, by) = (step.again.clone(), self.who(project).me);
        let [command, should, said] = [command, should, said].map(str::to_string);
        let new = Checked { step: step.key.clone(), command, should, said, right, again, by, at: now.to_rfc3339() };
        self.change_answers(&plan, |answers| {
            let is_same = |it: &Checked| (it.by, &it.command, &it.again) == (new.by, &new.command, &new.again);
            answers.checked.retain(|_, it| !(was_at(&it.step, step) && is_same(it)));
            answers.checked.insert(now.format("%Y-%m-%d-%H%M%S-%3f").to_string(), new);
        })?;
        Ok(right)
    }
}

#[cfg(test)]
#[path = "plan_compare_tests.rs"]
mod tests;
