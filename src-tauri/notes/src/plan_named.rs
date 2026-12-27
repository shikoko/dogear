//! Finds what a change to a test plan means by a name: one of its steps, or one of its sections.

use std::ops::Range;

use crate::plan::{self, Line, Plan, Section, Step, line};
use crate::plan_change::{Change, Wrong, wrong};
use crate::plan_check::{Mistake, mistakes};
use crate::plan_keys::normal;
use crate::plan_step::own_id;
use crate::plan_ways::{NOTHING_ASKS, only_if};

/// The lines that a new step goes after: those of a step, or of a section that has none.
pub(crate) fn place_for(plan: &Plan, change: &Change) -> std::result::Result<Range<usize>, Wrong> {
    if !change.after.trim().is_empty() {
        return named(plan, &change.after, "after").map(|step| step.lines.clone());
    }
    let name = normal(&change.section);
    if name.is_empty() {
        return Err(wrong("Say where it goes: `after` which step, or at the end of which `section`."));
    }
    let section = &plan.sections[section_called(plan, &change.section)?];
    Ok(section.steps.last().map_or(&section.lines, |step| &step.lines).clone())
}

/// Which section has this name.
pub(crate) fn section_called(plan: &Plan, name: &str) -> std::result::Result<usize, Wrong> {
    let is_it = |section: &Section| normal(name_of(section)) == normal(name);
    plan.sections.iter().position(is_it).ok_or_else(|| {
        let names: Vec<_> = plan.sections.iter().map(|it| format!("\"{}\"", name_of(it))).collect();
        let name = name.trim();
        wrong(format!(
            "The plan has no section called \"{name}\". It has {}. `send_plan` can add one.",
            names.join(", ")
        ))
    })
}

/// The one with the text to change. None is under the title, where there's no heading yet.
pub(crate) fn section_for_text(plan: &Plan, name: &str) -> std::result::Result<Option<usize>, Wrong> {
    if name.trim().is_empty() {
        return Ok(None);
    }
    section_called(plan, name).map(|at| Some(at).filter(|at| !plan.sections[*at].name.is_empty()))
}

/// The step that goes by this. `field` is where the change says it.
pub(crate) fn named<'a>(plan: &'a Plan, id: &str, field: &str) -> std::result::Result<&'a Step, Wrong> {
    if id.trim().is_empty() {
        return Err(wrong(format!("Say which step in `{field}`.")));
    }
    find(plan, id).ok_or_else(|| wrong(format!("The plan has no step that goes by \"{}\".", id.trim())))
}

/// The step that goes by this id, or by these words if it has none.
pub(crate) fn find<'a>(plan: &'a Plan, named: &str) -> Option<&'a Step> {
    // It can be written as it is in the plan.
    let own = own_id(named).1;
    let named = if own.is_empty() { named.trim() } else { &own };
    let is_it = |name: &str| name == named || name == normal(named);
    let was = |step: &&Step| if step.whole.is_empty() { &step.was } else { &step.whole }.iter().any(|it| is_it(it));
    let found = plan.steps().find(|step| is_it(step.id_to_keep())).or_else(|| plan.steps().find(was));
    // One for a Yes or a No goes by its words after that.
    found.or_else(|| only_if(named).and_then(|(_, words)| find(plan, words)))
}

/// Reads the one step that a change has.
pub(crate) fn one_step(text: &str) -> std::result::Result<Step, Wrong> {
    if text.trim().is_empty() {
        return Err(wrong("Write the whole step in `step`."));
    }
    let mut found = mistakes(text);
    // Whether a step before it asks something only shows in the whole plan.
    found.retain(|it| it.words != NOTHING_ASKS);
    if !found.is_empty() {
        return Err(found);
    }
    let plan = plan::read_all(text);
    let is_item = |step: &&Step| {
        text.lines().nth(step.lines.start).is_some_and(|it| matches!(line(it), Line::Bullet(_) | Line::Numbered(_)))
    };
    let Some(step) = plan.steps().next().filter(is_item) else { return Err(wrong("Start the step with \"- \".")) };
    let other = text.lines().enumerate().find(|(at, line)| !line.trim().is_empty() && !step.lines.contains(at));
    if let Some((at, _)) = other {
        let words = "This isn't part of the step. Give each step a change of its own.".into();
        return Err(vec![Mistake { line: at + 1, words }]);
    }
    let mut step = step.clone();
    if let Some((_, words)) = only_if(&step.text) {
        step.text = words.into();
    }
    Ok(step)
}

/// The results call the ones without a heading that, too.
fn name_of(section: &Section) -> &str {
    if section.name.is_empty() { "Steps" } else { &section.name }
}

/// What each step goes by, a line for each section.
pub(crate) fn ids(plan: &Plan) -> String {
    let mut lines = Vec::new();
    for section in plan.sections.iter().filter(|section| !section.steps.is_empty()) {
        let mut words = format!("- {}:", name_of(section));
        let mut last = None;
        // Steps that come from the same item have the same.
        for step in section.steps.iter().filter(|step| last.replace(step.lines.start) != Some(step.lines.start)) {
            words += &format!(" [id: {}]", step.id_to_keep());
        }
        lines.push(words);
    }
    lines.join("\n")
}
