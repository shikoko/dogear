//! Who tests a plan of a shared project: anyone, one of you, or everyone. The agent can say it, with `For:` under the title,
//! and what a person chooses counts more. A plan for one person is only marked as theirs: anyone can still start it. One for
//! everyone doesn't lock, and each of you answers all of it (plan_each.rs).

use serde::Serialize;

use crate::error::{Error, Result};
use crate::plan::Plan;
use crate::plan_answers::Answers;
use crate::plan_check::Mistake;
use crate::plan_head::About;
use crate::plans::ListedPlan;
use crate::store::Store;
use crate::who::{Somebody, Who};

const ANYONE: &str = "anyone";
const EVERYONE: &str = "everyone";

/// Who tests a plan, as the windows show it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase", tag = "who")]
pub enum Testers {
    /// Whoever starts it first.
    #[default]
    Anyone,
    One(Somebody),
    Everyone,
}

impl Testers {
    /// `words` are a person's name or number, or one of the two words.
    fn read(words: &str, who: &Who) -> Option<Self> {
        let words = words.trim().trim_end_matches('.').to_lowercase();
        match words.as_str() {
            "" => None,
            ANYONE => Some(Self::Anyone),
            EVERYONE => Some(Self::Everyone),
            _ => {
                let is_it = |it: &Somebody| it.name.to_lowercase() == words || it.number.to_string() == words;
                who.members().into_iter().find(is_it).map(Self::One)
            }
        }
    }

    /// What somebody chose, or else what the agent says.
    pub(crate) fn of(plan: &Plan, answers: &Answers, who: &Who) -> Self {
        if who.members().len() < 2 {
            return Self::Anyone;
        }
        let chosen = answers.testers.as_deref().and_then(|words| Self::read(words, who));
        chosen.or_else(|| Self::read(&plan.meant_for, who)).unwrap_or_default()
    }
}

/// The plan is for somebody who isn't there.
pub(crate) fn mistake(plan: &Plan, who: &Who) -> Option<Mistake> {
    let names: Vec<_> = who.members().into_iter().map(|it| format!("`For: {}`", it.name)).collect();
    if names.len() < 2 || plan.meant_for.is_empty() || Testers::read(&plan.meant_for, who).is_some() {
        return None;
    }
    let words = format!(
        "There's nobody called \"{}\" in this project. Write {} or `For: everyone`, or leave the line out.",
        plan.meant_for,
        names.join(", ")
    );
    Some(Mistake { line: plan.head.place(About::For).start + 1, words })
}

/// What an agent has to know about a plan that it sent, if others are in the project.
pub(crate) fn about(plan: &ListedPlan, who: &Who) -> String {
    let members = who.members();
    let [first @ .., last] = members.as_slice() else { return String::new() };
    if plan.testers == Testers::Everyone {
        return "\n\nEveryone in the project tests this one. `read_results` says what each of them answered, and whose answer \
                counts where they don't agree."
            .into();
    }
    if first.is_empty() || !plan.plan.meant_for.is_empty() {
        return String::new();
    }
    let first: Vec<_> = first.iter().map(|it| it.name.as_str()).collect();
    format!(
        "\n\n{} and {} test this project. Whoever starts the plan first tests it. If it's for one of them, say so on a line \
         under the title, like `For: {}`. When you want to hear what each of them thinks, as about how something looks, write \
         `For: everyone`.",
        first.join(", "),
        last.name,
        last.name
    )
}

impl Store {
    /// You say who tests a plan: `anyone`, `everyone` or a person's number. Not once there's an answer in it.
    pub fn set_testers(&self, project: &str, name: &str, testers: &str) -> Result<()> {
        let (plan, who) = (self.plan(project, name)?, self.who(project));
        if plan.has_answers() {
            return Err(Error::said("Somebody has answered a step of it already."));
        }
        if Testers::read(testers, &who).is_none() {
            return Err(Error::said("They aren't in this project any more."));
        }
        self.change_answers(&plan, |answers| {
            answers.testers = Some(testers.to_lowercase());
            answers.asked.clear();
        })
    }
}

#[cfg(test)]
#[path = "plan_testers_tests.rs"]
mod tests;
