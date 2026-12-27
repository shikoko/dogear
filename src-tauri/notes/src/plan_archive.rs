//! The archive: test plans that newer ones replace. An AI can say that of one, with a line under its title, and the plan
//! leaves your list. Nothing of it is deleted, and you can put it back. Only you can delete one.

use crate::error::Result;
use crate::plan::Step;
use crate::plan_answers::Answer;
use crate::plan_change::{Action, Change};
use crate::plan_move::Moves;
use crate::plans::ListedPlan;
use crate::store::Store;

/// A plan's name as an AI writes it.
pub(crate) fn plain_name(name: &str) -> &str {
    name.trim().trim_matches(['`', '"']).trim()
}

impl Store {
    /// Takes a plan out of the archive. It stays in your list, unless an AI says that other plans replace it.
    pub fn put_back(&self, project: &str, name: &str) -> Result<()> {
        let plan = self.plan(project, name)?;
        self.change_answers(&plan, |answers| answers.back = plan.plan.newer.clone())
    }

    /// Why these changes can't put the plan in the archive, each with which change that is.
    pub(crate) fn not_to_archive(&self, plan: &ListedPlan, changes: &[Change], moves: &Moves) -> Vec<(usize, String)> {
        let plans: Vec<_> = self.plans().into_iter().filter(|it| it.project == plan.project).collect();
        let mut found = Vec::new();
        for (at, change) in changes.iter().enumerate().filter(|(_, change)| change.action == Action::Replaced) {
            for name in change.by.iter().map(|name| plain_name(name)) {
                let words = match plans.iter().find(|it| it.name == name) {
                    None => format!(
                        "There's no plan called \"{name}\". Send the new plans first, and use the names they get."
                    ),
                    Some(it) if it.name == plan.name => "A plan can't replace itself.".into(),
                    Some(it) if it.archived => format!("`{}` is in the archive itself.", it.name),
                    Some(_) => continue,
                };
                found.push((at, words));
            }
            let is_new = |(key, answer): &(&String, &Answer)| !answer.told && !moves.has(key);
            let new = plan.answers.iter().filter(is_new).count();
            if new > 0 {
                let answers = if new == 1 { "an answer".into() } else { format!("{new} answers") };
                found.push((
                    at,
                    format!("It has {answers} that you haven't read. Read them first, with `read_results`."),
                ));
            }
        }
        found
    }

    /// The steps without an answer that none of the plans that replace this one has.
    pub(crate) fn left_behind<'a>(&self, plan: &'a ListedPlan) -> Vec<&'a Step> {
        let newer = plan.plan.newer.iter().filter_map(|name| self.plan(&plan.project, name).ok());
        let newer: Vec<_> = newer.collect();
        let is_there = |step: &Step| newer.iter().any(|plan| plan.plan.steps().any(|it| it.is_same(step)));
        plan.steps().filter(|step| !plan.answers.contains_key(&step.key) && !is_there(step)).collect()
    }
}

#[cfg(test)]
#[path = "plan_archive_tests.rs"]
mod tests;
