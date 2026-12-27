//! Which test plan is another version of one that's there. It takes that one's place, and the steps that are in both keep
//! their answers.

use crate::plan::{Plan, Step};
use crate::plan_keys::normal;
use crate::plan_order::part_of;
use crate::plans::ListedPlan;
use crate::store::Store;

impl Store {
    /// The plan whose place a new one takes: the one for the same work. A finished one that has nothing in common with it
    /// stays as it is.
    pub(crate) fn replaced_by(&self, project: &str, new: &Plan) -> Option<ListedPlan> {
        let its: Vec<_> = self.plans().into_iter().filter(|old| old.project == project && !old.archived).collect();
        // In a round, another plan can have had this one's place, and its title says more.
        let titled = its.iter().find(|old| old.plan.is_beside(new) && has_same_title(&old.plan, new));
        let old = titled.or_else(|| its.iter().find(|old| is_same_work(old, new)))?;
        let goes_on = old.is_live() || has_any(&old.plan, new);
        goes_on.then(|| old.clone())
    }
}

fn is_same_work(old: &ListedPlan, new: &Plan) -> bool {
    match (old.plan.round.is_empty(), new.round.is_empty()) {
        (true, true) => is_named_the_same(&old.plan, new),
        (false, false) => old.plan.is_beside(new) && old.plan.order == new.order && has_most(&old.plan, new),
        // It's in a round from now on, or the agent left that out. The other plans of the round have the same branch, so
        // it has to be this one by its steps too.
        _ => is_named_the_same(&old.plan, new) && has_most(&old.plan, new) && has_answered(old, new),
    }
}

/// The same branch, or the same title if one doesn't say its branch. Two parts of a round aren't, even on the same branch.
fn is_named_the_same(one: &Plan, other: &Plan) -> bool {
    if part_of(one).zip(part_of(other)).is_some_and(|(one, other)| one.number != other.number) {
        return false;
    }
    if !one.branch.is_empty() && !other.branch.is_empty() {
        one.branch == other.branch
    } else {
        has_same_title(one, other)
    }
}

fn has_same_title(one: &Plan, other: &Plan) -> bool {
    !one.title.is_empty() && normal(&one.title) == normal(&other.title)
}

fn has(plan: &Plan, step: &Step) -> bool {
    plan.steps().any(|it| it.is_same(step))
}

fn has_any(old: &Plan, new: &Plan) -> bool {
    old.steps().any(|step| has(new, step))
}

/// Most steps of each are in the other too.
fn has_most(old: &Plan, new: &Plan) -> bool {
    let both = old.steps().filter(|step| has(new, step)).count();
    2 * both > old.steps().count().max(new.steps().count())
}

/// Nothing you said about the old one would be lost.
fn has_answered(old: &ListedPlan, new: &Plan) -> bool {
    let is_answered = |step: &&Step| old.answers.contains_key(&step.key) || old.before.contains_key(&step.key);
    old.plan.steps().filter(is_answered).all(|step| has(new, step))
}

#[cfg(test)]
#[path = "plan_same_tests.rs"]
mod tests;
