//! What an AI hears about the round of testing that a plan belongs to.

use std::fmt::Write;

use super::archive;
use crate::plan::Plan;
use crate::plan_head::About;
use crate::plans::ListedPlan;

/// Its place, if it says so.
pub fn place(plan: &Plan) -> String {
    format!("It's number {} in the round \"{}\" now.", About::Order.of(plan), plan.round)
}

/// For an AI that just sent or moved it. `plans` are the project's.
pub fn about(plan: &ListedPlan, plans: &[ListedPlan]) -> String {
    if plan.archived {
        return String::new();
    }
    if plan.plan.round.is_empty() {
        let is_part = plan.part.is_some_and(|part| part.of().is_some());
        let better = "\n\nIts title says which part of a round it is. With the lines `Round:` and `Order:` under the title, \
                      Dogear shows the round as one group, and the title only has to say what they test. The action \
                      `round` of `change_plan` adds them, and `title` changes the title.";
        return if is_part { better.into() } else { String::new() };
    }
    let round = beside(plan, plans);
    let mut words = format!("\n\n{} The round has {}.", place(&plan.plan), in_plans(round.len()));
    let same = round.iter().find(|it| it.name != plan.name && it.number() == plan.number());
    if let Some(same) = same {
        let _ = write!(
            words,
            " `{}` has that place too. Give each its own `order`, with the action `round` of `change_plan`.",
            same.name
        );
    }
    words
}

/// How far they are in each plan of the round. Empty if it's in none.
pub fn so_far(plan: &ListedPlan, plans: &[ListedPlan]) -> String {
    if plan.archived {
        return format!("\n{}\n", archive::is_there(plan));
    }
    let round = beside(plan, plans);
    if round.is_empty() {
        return String::new();
    }
    let over = round.iter().filter(|plan| plan.is_done()).count();
    let mut words = format!(
        "\nIt's in the round \"{}\". They're done with {over} of its {}, in this order:\n",
        plan.plan.round,
        in_plans(round.len())
    );
    for it in round {
        let _ = writeln!(words, "{}", in_a_line(it, it.name == plan.name));
    }
    words
}

fn in_a_line(plan: &ListedPlan, is_this: bool) -> String {
    let steps: Vec<_> = plan.steps().collect();
    let answers: Vec<_> = steps.iter().filter_map(|step| plan.answers.get(&step.key)).collect();
    let mut words = format!("- `{}`, {}: {} of {} steps", plan.name, plan.plan.title, answers.len(), steps.len());
    if plan.ended && answers.len() < steps.len() {
        words += ", and they ended it";
    } else if plan.is_waiting() {
        words += ", and it's marked as not ready";
    }
    let new = answers.iter().filter(|answer| !answer.told).count();
    if is_this {
        words += ". This is the one above.";
    } else if new > 0 {
        let _ = write!(words, ". You haven't read {new} of the answers.");
    }
    words
}

/// The one an AI means without a name: the newest. In a round, that's the one they did something in last, or the first if
/// they haven't started. `plans` are the project's, the newest first.
pub fn newest(plans: &[ListedPlan]) -> Option<&ListedPlan> {
    let newest = plans.iter().find(|plan| !plan.archived).or_else(|| plans.first())?;
    let round = beside(newest, plans);
    let went = round.iter().filter(|plan| plan.went.is_some()).max_by_key(|plan| plan.went);
    Some(went.or(round.first()).copied().unwrap_or(newest))
}

/// The plans of its round, in their order. None if it's in none. The ones in the archive don't count.
fn beside<'a>(plan: &ListedPlan, plans: &'a [ListedPlan]) -> Vec<&'a ListedPlan> {
    let mut round: Vec<_> = plans.iter().filter(|it| !it.archived && it.plan.is_beside(&plan.plan)).collect();
    round.sort_by_key(|plan| plan.number());
    round
}

fn in_plans(count: usize) -> String {
    if count == 1 { "one plan".into() } else { format!("{count} plans") }
}
