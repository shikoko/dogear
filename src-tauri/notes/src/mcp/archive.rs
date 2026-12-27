//! What an AI hears about the archive: the plans that newer ones replace (plan_archive.rs).

use std::fmt::Write;

use super::pages::AT_ONCE;
use crate::error::{Error, Result};
use crate::plan::Plan;
use crate::plan_change::{Action, Change};
use crate::plan_check::Mistake;
use crate::plan_head::About;
use crate::plans::ListedPlan;
use crate::store::Store;

fn names<'a>(names: impl IntoIterator<Item = &'a String>) -> String {
    names.into_iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ")
}

/// Whether it's there, and what replaced it.
pub fn is_there(plan: &ListedPlan) -> String {
    let newer = names(&plan.plan.newer);
    if plan.archived {
        format!(
            "It's in the archive, because it's replaced by {newer}. The person doesn't have it in their list any more. \
             Nothing of it is deleted, and `read_results` still reads it."
        )
    } else {
        format!("It says that it's replaced by {newer}, but the person put it back in their list, so it stays there.")
    }
}

/// What nobody tests any more, now that it's there.
pub fn left_behind(store: &Store, plan: &ListedPlan) -> String {
    let left = store.left_behind(plan);
    if left.is_empty() || !plan.archived {
        return String::new();
    }
    let mut words = String::from(
        "\n\nThese steps had no answer yet, and no plan that replaces it has them. Add the ones that still have to be tested \
         there, with the same `[id: …]`:",
    );
    for step in left.iter().take(AT_ONCE) {
        let _ = write!(words, "\n- `{}`", step.id_to_keep());
    }
    if left.len() > AT_ONCE {
        let _ = write!(words, "\n- And {} more.", left.len() - AT_ONCE);
    }
    words
}

/// A plan that's sent as one that others replace: the person would never see it.
pub fn mistake(plan: &Plan) -> Option<Mistake> {
    let words = "Leave this line out. Only a plan that's there already can be replaced, with the action `replaced` of \
                 `change_plan`.";
    let line = plan.head.place(About::Newer).start + 1;
    (!plan.newer.is_empty()).then(|| Mistake { line, words: words.into() })
}

/// Nobody would see another change to a plan that's in the archive. Its steps can still move to a newer one.
pub fn can_change(plan: &ListedPlan, changes: &[Change]) -> Result<()> {
    let is_fine = |change: &Change| matches!(change.action, Action::Replaced | Action::Move);
    if !plan.archived || changes.iter().all(is_fine) {
        return Ok(());
    }
    let newer = names(&plan.plan.newer);
    Err(Error::said(format!(
        "`{}` is in the archive, so the person wouldn't see this. Change what replaced it instead: {newer}.",
        plan.name
    )))
}

/// The names of the project's other plans. The ones of its round are said already, with how far they are.
pub fn others(plan: &ListedPlan, plans: &[ListedPlan]) -> String {
    let is_said =
        |it: &&ListedPlan| it.name == plan.name || (!plan.archived && !it.archived && it.plan.is_beside(&plan.plan));
    let (old, others): (Vec<_>, Vec<_>) = plans.iter().filter(|it| !is_said(it)).partition(|it| it.archived);
    let mut words = String::new();
    if !others.is_empty() {
        let _ = write!(
            words,
            "\nThe other plans for {}, newest first: {}.",
            plan.project,
            names(others.iter().map(|it| &it.name))
        );
    }
    if !old.is_empty() {
        let _ = write!(words, "\nIn the archive: {}.", names(old.iter().map(|it| &it.name)));
    }
    words
}
