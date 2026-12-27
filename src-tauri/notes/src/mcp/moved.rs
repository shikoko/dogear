//! What an AI hears about the steps that it moved to other plans (plan_move.rs).

use std::fmt::Write;

use crate::plan_archive::plain_name;
use crate::plan_change::{Action, Change};
use crate::plan_named::find;
use crate::plans::ListedPlan;
use crate::store::Store;

/// Where a step is now, and if what they said about it is there too.
pub fn went(plans: &[ListedPlan], change: &Change) -> String {
    let name = plain_name(&change.to);
    let id = change.id.trim();
    let there = plans.iter().find(|plan| plan.name == name);
    let is_said = there.is_some_and(|plan| {
        let step = find(&plan.plan, id);
        step.is_some_and(|step| plan.answers.contains_key(&step.key) || plan.before.contains_key(&step.key))
    });
    let said = if is_said { "It keeps its answer." } else { "It had no answer yet." };
    format!("Moved `{id}` to `{name}`. {said}")
}

/// The plans that these changes moved steps to, as they are now.
pub fn targets(store: &Store, project: &str, changes: &[Change]) -> Vec<ListedPlan> {
    let mut names: Vec<&str> = Vec::new();
    for change in changes.iter().filter(|change| change.action == Action::Move) {
        let name = plain_name(&change.to);
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names.into_iter().filter_map(|name| store.plan(project, name).ok()).collect()
}

/// How much there is to do in each of them.
pub fn how_many(plans: &[ListedPlan]) -> String {
    let mut words = String::new();
    for plan in plans {
        let (all, left) = (plan.steps().count(), plan.steps().filter(|it| !plan.answers.contains_key(&it.key)).count());
        let _ = write!(words, "\n\n`{}` has {all} steps now, and {left} of them are left to do.", plan.name);
    }
    words
}
