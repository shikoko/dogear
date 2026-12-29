//! Which test plan comes first. An agent can split a round of testing into several plans, and says in each one which round
//! that is and where it comes in it. Plans from before that say in their titles which part they are.

use std::collections::HashSet;
use std::time::Duration;

use serde::Serialize;

use crate::plan::{Plan, Step};
use crate::plan_keys::normal;
use crate::plans::ListedPlan;
use crate::store::Store;

/// A note made this long after you last did something with a plan isn't about it.
const RECENT: Duration = Duration::from_secs(12 * 60 * 60);

/// Which part of a round a plan is, and of how many if it says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Part {
    pub(crate) number: u32,
    of: Option<u32>,
}

impl Part {
    pub(crate) fn of(self) -> Option<u32> {
        self.of
    }
}

/// "Rain, part 2 of 5", "Rain (2/5)" and "2. Rain" are all the second one.
pub(crate) fn part_in(words: &str) -> Option<Part> {
    let lower = words.trim().to_lowercase().replace('/', " of ");
    let split: Vec<_> = lower.split(|it: char| !it.is_alphanumeric()).filter(|word| !word.is_empty()).collect();
    let number = |at: usize| split.get(at)?.parse().ok().filter(|number| (1..100).contains(number));
    let of = |at: usize| {
        let (first, last) = (number(at)?, number(at + 2)?);
        (split[at + 1] == "of" && first <= last).then_some(Part { number: first, of: Some(last) })
    };
    let named = || {
        let at = split.iter().position(|word| *word == "part")? + 1;
        number(at).map(|number| Part { number, of: None })
    };
    let leading = || {
        let digits = lower.len() - lower.trim_start_matches(|it: char| it.is_ascii_digit()).len();
        let marked = lower[digits..].starts_with([')', ':', '-']) || lower[digits..].starts_with(". ");
        number(0).filter(|_| digits > 0 && marked).map(|number| Part { number, of: None })
    };
    (0..split.len()).find_map(of).or_else(named).or_else(leading)
}

/// Which part it says it is.
pub(crate) fn part_of(plan: &Plan) -> Option<Part> {
    let order = plan.order.filter(|_| !plan.round.is_empty()).map(|number| Part { number, of: None });
    order.or_else(|| part_in(&plan.title)).or_else(|| part_in(&plan.branch))
}

impl Plan {
    /// They say that they're in the same round.
    pub(crate) fn is_beside(&self, other: &Self) -> bool {
        !self.round.is_empty() && normal(&self.round) == normal(&other.round)
    }
}

/// Puts the plans of a round together, from the first to the last. A project's plans with only a number in their titles are
/// together, too. Those don't always say it in the same way ("1. Pull" and "Rain, part 2 of 10"), so only the number counts.
/// Of two with the same one, the newest comes first. Any other plan is on its own. `plans` are the newest first, and so are
/// the groups.
fn together(plans: Vec<ListedPlan>) -> Vec<Vec<ListedPlan>> {
    let mut groups: Vec<Vec<ListedPlan>> = Vec::new();
    for plan in plans {
        let numbered = |it: &ListedPlan| it.plan.round.is_empty() && it.part.is_some();
        let goes_with = |it: &ListedPlan| {
            it.project == plan.project && (it.plan.is_beside(&plan.plan) || (numbered(it) && numbered(&plan)))
        };
        match groups.iter_mut().find(|group| group.iter().any(goes_with)) {
            Some(group) => group.push(plan),
            None => groups.push(vec![plan]),
        }
    }
    for group in &mut groups {
        group.sort_by_key(ListedPlan::number);
    }
    groups
}

/// The one you were at, the next one after it that `fits`, or else the first. In a shared project it's the one you've
/// started, as the others also go from plan to plan.
fn next_in(group: &[ListedPlan], fits: impl Fn(&ListedPlan) -> bool) -> Option<&ListedPlan> {
    let yours = group.iter().filter(|plan| plan.is_mine() || (plan.went.is_some() && !plan.is_taken()));
    let yours = yours.max_by_key(|plan| (plan.is_mine() && plan.is_live(), plan.went));
    let after = group.iter().filter(|plan| yours.is_some_and(|yours| plan.number() > yours.number()));
    yours.into_iter().chain(after).chain(group).find(|plan| fits(plan))
}

/// This project's, or else the first.
pub fn first_for<T>(project: Option<&str>, all: Vec<T>, of: impl Fn(&T) -> &str) -> Option<T> {
    let its = all.iter().position(|it| Some(of(it)) == project).unwrap_or_default();
    all.into_iter().nth(its)
}

fn is_ready(plan: &ListedPlan) -> bool {
    plan.is_free() && !plan.is_waiting() && !plan.waits_for_others()
}

impl ListedPlan {
    /// One without a number comes after the others in its round.
    pub(crate) fn number(&self) -> u32 {
        self.part.map_or(u32::MAX, |part| part.number)
    }
}

impl Store {
    /// Every plan, in the order to list them: the newest first, and the ones of a round together, in their order.
    pub fn plans_in_order(&self) -> Vec<ListedPlan> {
        together(self.plans()).into_iter().flatten().collect()
    }

    /// The plan to show for this project, or for the first of the others if it has none to test. It's from the group that
    /// you or your agent did something with last. If that one is finished, it's from the newest. An older one that you left
    /// doesn't come back by itself. One that isn't ready yet only says why, so any that is comes before it. One that
    /// somebody else is on only shows if there's no other, or if they took it over from you.
    pub fn live_plan(&self, project: Option<&str>) -> Option<ListedPlan> {
        first_for(project, self.live_plans(), |plan| &plan.project)
    }

    /// The same for every project that has one to test.
    pub fn live_plans(&self) -> Vec<ListedPlan> {
        let is_lost = |plan: &ListedPlan| plan.is_taken() && plan.held.as_ref().is_some_and(|held| held.lost);
        self.first_plans(&[&is_lost, &is_ready, &ListedPlan::is_free, &ListedPlan::is_live])
    }

    /// The same, for the next one that nobody else is on.
    pub fn free_plan(&self, project: Option<&str>) -> Option<ListedPlan> {
        first_for(project, self.first_plans(&[&is_ready, &ListedPlan::is_free]), |plan| &plan.project)
    }

    /// What you can go on with after this plan: the next one in its round, or else one before it there. Then it's any other of
    /// its project, and then one of another. You ask for it yourself, so it can be an older one that you left. The notebook
    /// chooses in the same way (Notebook.tsx).
    pub fn plan_after(&self, project: &str, name: &str) -> Option<ListedPlan> {
        let all = together(self.plans());
        let is_it = |plan: &ListedPlan| plan.project == project && plan.name == name;
        let fits = |plan: &&ListedPlan| {
            !is_it(plan) && plan.is_live() && plan.left() > 0 && !plan.is_waiting() && !plan.is_taken()
        };
        let its = all.iter().find(|group| group.iter().any(is_it)).map_or(&[][..], Vec::as_slice);
        let number = its.iter().find(|plan| is_it(plan)).map(ListedPlan::number);
        let after = its.iter().filter(|plan| Some(plan.number()) > number);
        let others = || all.iter().flatten();
        let beside = others().filter(|plan| plan.project == project);
        after.chain(its).chain(beside).chain(others()).find(fits).cloned()
    }

    /// In each project the first that any of these fits, or else the ones after it.
    fn first_plans(&self, fits: &[&dyn Fn(&ListedPlan) -> bool]) -> Vec<ListedPlan> {
        // One that was just replaced is the newest file.
        let all = together(self.plans().into_iter().filter(|plan| !plan.archived).collect());
        let project_of = |group: &[ListedPlan]| group.first().map(|plan| plan.project.clone());
        let mut seen = HashSet::new();
        let mut projects: Vec<_> = all.iter().filter_map(|group| project_of(group)).collect();
        projects.retain(|project| seen.insert(project.clone()));
        let first_in = |project: &String| {
            let its: Vec<_> = all.iter().filter(|group| project_of(group).as_ref() == Some(project)).collect();
            let is_yours = |group: &[ListedPlan]| group.iter().any(|plan| plan.is_mine() && plan.is_live());
            let used = |group: &[ListedPlan]| group.iter().map(ListedPlan::used).max();
            // The last of the ones that are the same is the newest.
            let last = its.iter().rev().max_by_key(|group| (is_yours(group), used(group)));
            let find = |fits: &dyn Fn(&ListedPlan) -> bool| {
                last.into_iter().chain(its.first()).find_map(|group| next_in(group, fits))
            };
            fits.iter().find_map(|fits| find(fits)).cloned()
        };
        projects.iter().filter_map(first_in).collect()
    }

    /// The plan a note made now in this project is probably about, and the step you're on.
    pub fn testing(&self, project: &str) -> Option<(ListedPlan, Step)> {
        let lately =
            |plan: &ListedPlan| plan.used().and_then(|used| used.elapsed().ok()).is_none_or(|ago| ago < RECENT);
        let plan = self.live_plan(Some(project)).filter(|plan| plan.project == project && lately(plan))?;
        if plan.is_waiting() || plan.is_taken() {
            return None;
        }
        let step = plan.step(&plan.on)?.clone();
        Some((plan, step))
    }
}

#[cfg(test)]
#[path = "plan_order_tests.rs"]
mod tests;
