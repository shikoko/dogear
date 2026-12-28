//! What an AI hears about the round of testing that a plan belongs to.

use std::fmt::Write;

use super::archive;
use super::inputs::ChangeRound;
use crate::done::Done;
use crate::error::{Error, Result};
use crate::plan::Plan;
use crate::plan_change::{Action, Change};
use crate::plan_head::About;
use crate::plan_round::in_ticks;
use crate::plans::ListedPlan;
use crate::store::Store;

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

/// Changes every plan of a round, but for the ones it leaves out. Also gives what it did in each.
pub fn change(store: &Store, project: &str, asked: &ChangeRound) -> Result<(String, Vec<Done>)> {
    let [round, version, reason, name] =
        [&asked.round, &asked.version, &asked.not_ready, &asked.new_name].map(|it| it.trim());
    if asked.ready && !reason.is_empty() {
        return Err(Error::said("Nothing is changed, because the plans can't be ready and `not_ready` at once."));
    }
    let mut changes = Vec::new();
    let mut now = String::new();
    if !version.is_empty() {
        changes.push(Change { version: version.into(), ..Change::new(Action::Version) });
        let _ = write!(now, "\n- The version is {version} now.");
    }
    if !reason.is_empty() {
        changes.push(Change { reason: reason.into(), ..Change::new(Action::NotReady) });
        let _ = write!(
            now,
            "\n- They're marked as not ready: \"{reason}\". The person sees that instead of the steps. Once they can test \
             them, call `change_round` with `ready`."
        );
    }
    if asked.ready {
        changes.push(Change::new(Action::Ready));
        now += "\n- They're ready to test, and the person sees their steps.";
    }
    if !name.is_empty() {
        changes.push(Change { round: name.into(), ..Change::new(Action::Round) });
        let _ = write!(now, "\n- The round is called \"{name}\" now.");
    }
    if changes.is_empty() {
        return Err(Error::said("Say what to change in the round: `version`, `not_ready`, `ready` or `new_name`."));
    }
    let after = store.change_round(project, round, &asked.except, &changes)?;
    let [changed, same, left_out, archived] = [&after.changed, &after.same, &after.left_out, &after.archived]
        .map(|names| (names.len(), in_ticks(names.iter().map(String::as_str))));
    let round = after.round;
    let mut words = match changed.0 {
        0 => format!("Nothing had to change in the round \"{round}\"."),
        count => format!("Changed {} of the round \"{round}\":\n{now}\n", in_plans(count)),
    };
    if left_out.0 > 0 {
        let _ = write!(words, "\nLeft out, as you asked: {}.", left_out.1);
        if !name.is_empty() {
            words += " They're still in the round with the old name.";
        }
    }
    if same.0 > 0 {
        let _ = write!(words, "\nThese were like that already: {}.", same.1);
    }
    if archived.0 > 0 {
        let _ = write!(words, "\nNot touched, because they're in the archive: {}.", archived.1);
    }
    let done = after.changed.into_iter().map(|plan| Done::changed(project, plan, &changes)).collect();
    Ok((words, done))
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
pub fn beside<'a>(plan: &ListedPlan, plans: &'a [ListedPlan]) -> Vec<&'a ListedPlan> {
    let mut round: Vec<_> = plans.iter().filter(|it| !it.archived && it.plan.is_beside(&plan.plan)).collect();
    round.sort_by_key(|plan| plan.number());
    round
}

fn in_plans(count: usize) -> String {
    if count == 1 { "one plan".into() } else { format!("{count} plans") }
}
