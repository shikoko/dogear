//! Moves steps from one test plan to others, so that a long plan can be split after you've started it. A step takes along
//! your answer, what you said the times before, how its commands went, its pictures, and the notes you made there.

use std::collections::BTreeMap;
use std::fs;

use crate::error::Result;
use crate::plan::{self, Plan, Section, Step};
use crate::plan_answers::Given;
use crate::plan_archive::plain_name;
use crate::plan_change::{Action, Change, Wrong, wrong};
use crate::plan_draft::Draft;
use crate::plan_named::{find, named, place_for, section_called};
use crate::plans::ListedPlan;
use crate::runs::{State, ran_at};
use crate::store::{Store, write_whole};

/// The steps that these changes move, and the plans they go to. Nothing is written until all of it is right.
pub(crate) struct Moves {
    from: ListedPlan,
    pub(crate) targets: Vec<Target>,
    gone: Vec<Gone>,
}

pub(crate) struct Target {
    pub(crate) plan: ListedPlan,
    /// Its text until now.
    pub(crate) before: String,
    pub(crate) draft: Draft,
}

/// All the steps that come from one item of the plan, as one that checks several notes is a step for each.
struct Gone {
    /// The change that moves it.
    by: usize,
    /// Which of the targets it goes to.
    to: usize,
    steps: Vec<Step>,
}

/// The steps that are written on the same lines as this one.
fn from_one_item(plan: &Plan, step: &Step) -> Vec<Step> {
    plan.steps().filter(|it| it.lines == step.lines).cloned().collect()
}

/// What every other step goes by.
fn other_keys(plan: &Plan, but: impl Fn(&Step) -> bool) -> Vec<&String> {
    plan.steps().filter(|step| !but(step)).map(|step| &step.key).collect()
}

/// Two steps with the same words and no id are told apart by their order, so an answer would end up at the other one.
fn mixed_up(plan: &str) -> Wrong {
    wrong(format!(
        "Another step in `{plan}` has the same words and no id. Give that one an `[id: …]` first, with `replace`, and then \
         move this one."
    ))
}

fn unreadable() -> Wrong {
    wrong("This step is written in a way that Dogear can't move. Add it there with `add`, and take it out here.")
}

impl Moves {
    /// The plans the steps go to, as they are now. Whoever calls this has the turn to change them.
    pub(crate) fn new(store: &Store, from: &ListedPlan, changes: &[Change]) -> Result<Self> {
        let mut moves = Self { from: from.clone(), targets: Vec::new(), gone: Vec::new() };
        for plan in store.moved_to(from, changes) {
            let before = fs::read_to_string(&plan.file)?;
            moves.targets.push(Target { draft: Draft::new(&before), plan, before });
        }
        Ok(moves)
    }

    /// Takes a step out of `draft` and puts it in the other plan.
    pub(crate) fn make(&mut self, draft: &mut Draft, at: usize, change: &Change) -> std::result::Result<(), Wrong> {
        let step = named(&draft.plan, &change.id, "id")?.clone();
        let steps = from_one_item(&draft.plan, &step);
        let name = plain_name(&change.to);
        if name.is_empty() {
            return Err(wrong("Write the name of the plan that it goes to in `to`."));
        }
        if name == self.from.name {
            return Err(wrong("It's in that plan already."));
        }
        let Some(to) = self.targets.iter().position(|it| it.plan.name == name) else {
            return Err(wrong(format!("There's no plan called \"{name}\" to move it to. `send_plan` makes one.")));
        };
        let target = &mut self.targets[to];
        if target.plan.archived {
            return Err(wrong(format!("`{name}` is in the archive, so the person wouldn't see it there.")));
        }
        let id = step.id_to_keep();
        if let Some(there) = find(&target.draft.plan, id) {
            // The new plan was sent with this step in it, so only what you said about it goes there.
            let there = from_one_item(&target.draft.plan, there);
            if let Some((here, there)) = said(&self.from, &steps).zip(said(&target.plan, &there))
                && here != there
            {
                return Err(wrong(format!(
                    "The person answered `{id}` in both plans. Take it out of one, with `remove`."
                )));
            }
        } else {
            let section = draft.plan.sections.iter().find(|it| it.steps.iter().any(|it| it.lines == step.lines));
            target.take_in(at, change, (draft, &step), section.map_or("", |section| &section.name))?;
        }
        let others = other_keys(&draft.plan, |it| it.lines == step.lines).into_iter().cloned().collect::<Vec<_>>();
        if !draft.take_out(&step) {
            return Err(unreadable());
        }
        if !other_keys(&draft.plan, |_| false).into_iter().eq(&others) {
            return Err(mixed_up(&self.from.name));
        }
        self.gone.push(Gone { by: at, to, steps });
        Ok(())
    }

    /// The names of the plans that got a step, in the order they did.
    pub(crate) fn went_to(&self) -> Vec<&str> {
        let mut names: Vec<&str> = Vec::new();
        for gone in &self.gone {
            let name = self.targets[gone.to].plan.name.as_str();
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names
    }

    pub(crate) fn has(&self, key: &str) -> bool {
        self.steps().any(|step| step.key == key)
    }

    fn steps(&self) -> impl Iterator<Item = &Step> {
        self.gone.iter().flat_map(|gone| &gone.steps)
    }

    /// The plan with the steps that moved still in it. They're not over, so nothing has to be kept of them here.
    pub(crate) fn with_these(&self, plan: &Plan) -> Plan {
        let mut plan = plan.clone();
        plan.sections.push(Section { steps: self.steps().cloned().collect(), ..Section::default() });
        plan
    }
}

/// What you said about these steps, now or before they had to be tested again.
fn said(plan: &ListedPlan, steps: &[Step]) -> Option<Vec<(crate::plan_answers::Verdict, String)>> {
    let of = |step: &Step| plan.answers.get(&step.key).or_else(|| plan.before.get(&step.key));
    let said: Vec<_> = steps.iter().filter_map(of).map(|said| (said.verdict, said.text.clone())).collect();
    Some(said).filter(|said| !said.is_empty())
}

impl Target {
    /// Puts the step where the change says, or else under the heading that it was under.
    fn take_in(
        &mut self,
        at: usize,
        change: &Change,
        (from, step): (&Draft, &Step),
        section: &str,
    ) -> std::result::Result<(), Wrong> {
        let text = from.text_of(&step.lines);
        let plan = plan::read_all(&text);
        let Some(new) = plan.steps().next() else { return Err(unreadable()) };
        let mut change = change.clone();
        if change.after.trim().is_empty() && change.section.trim().is_empty() {
            change.section = if section.is_empty() { "Steps".into() } else { section.into() };
        }
        let name = change.section.trim();
        if change.after.trim().is_empty() && name != "Steps" && section_called(&self.draft.plan, name).is_err() {
            self.draft.add_section(at, name);
        }
        let beside = place_for(&self.draft.plan, &change).map_err(|_| {
            wrong(format!("Say where in `{}` it goes: `after` which step, or in which `section`.", self.plan.name))
        })?;
        let marks = if step.id.is_empty() { format!(" [id: {}]", step.id_to_keep()) } else { String::new() };
        let others = other_keys(&self.draft.plan, |_| false).into_iter().cloned().collect::<Vec<_>>();
        if !self.draft.put_step(at, beside.end..beside.end, beside.start, (&text, new), &marks) {
            return Err(unreadable());
        }
        let own = beside.end..beside.end + text.lines().count();
        if !other_keys(&self.draft.plan, |it| own.contains(&it.lines.start)).into_iter().eq(&others) {
            return Err(mixed_up(&self.plan.name));
        }
        Ok(())
    }
}

impl Store {
    /// The other plans that these changes move steps to.
    fn moved_to(&self, from: &ListedPlan, changes: &[Change]) -> Vec<ListedPlan> {
        let mut names: Vec<_> =
            changes.iter().filter(|it| it.action == Action::Move).map(|it| plain_name(&it.to)).collect();
        names.sort_unstable();
        names.dedup();
        names.retain(|name| *name != from.name);
        names.into_iter().filter_map(|name| self.plan(&from.project, name).ok()).collect()
    }

    /// Those plans still say which step each answer is for.
    pub(crate) fn settle_targets(&self, from: &ListedPlan, changes: &[Change]) -> Result<()> {
        self.moved_to(from, changes).iter().try_for_each(|plan| self.settle(plan))
    }

    /// Why a step can't move now, each with which change that is.
    pub(crate) fn not_to_move(&self, moves: &Moves) -> Vec<(usize, String)> {
        let runs = self.runs(&moves.from.project, &moves.from.name);
        let is_running = |step: &Step| runs.iter().any(|run| run.state == State::Running && ran_at(run, step));
        let running = moves.gone.iter().filter(|gone| gone.steps.iter().any(is_running));
        running.map(|gone| (gone.by, "Its command is running now. Move it once that's done.".into())).collect()
    }

    /// Writes the steps down where they go, and what you said about them, before anything of that leaves the old plan. Whoever
    /// calls this has the turn to change them.
    pub(crate) fn move_out(&self, moves: &Moves) -> Result<()> {
        let old = &moves.from;
        let mut given = self.given(old)?;
        for (at, target) in moves.targets.iter().enumerate() {
            write_whole(&target.plan.file, target.draft.text().as_bytes())?;
            let plan = self.plan(&old.project, &target.plan.name)?;
            let steps: Vec<_> = moves.gone.iter().filter(|gone| gone.to == at).flat_map(|gone| &gone.steps).collect();
            let keys = |step: &Step| (step.clone(), now_at(&plan, step));
            let steps: Vec<_> = steps.into_iter().map(keys).collect();
            self.copy_runs(old, &plan, &steps)?;
            let pictures = given.take_pictures(&steps);
            self.copy_pictures(old, &plan, &pictures)?;
            let checked = given.take_checked(&steps);
            let said: Vec<Given> = steps.iter().filter_map(|(step, key)| given.take(&step.key, key)).collect();
            self.write_answers(&plan, |answers| {
                said.into_iter().for_each(|it| answers.give(it));
                answers.pictures.extend(pictures);
                answers.checked.extend(checked);
            })?;
        }
        let steps: Vec<_> = moves.steps().collect();
        let mut pictures = BTreeMap::new();
        self.write_answers(old, |answers| {
            steps.iter().for_each(|step| drop(answers.take(&step.key, "")));
            let gone: Vec<_> = steps.iter().map(|step| ((*step).clone(), String::new())).collect();
            pictures = answers.take_pictures(&gone);
            answers.take_checked(&gone);
        })?;
        self.drop_pictures(old, &pictures);
        self.drop_runs(old, &steps)
    }

    /// The notes you made at those steps say where they are now.
    pub(crate) fn notes_follow(&self, moves: &Moves) -> Result<()> {
        let old = &moves.from;
        let made = self.list().into_iter().filter(|it| it.project == old.project && it.note.plan == old.name);
        let made: Vec<_> = made.filter(|it| it.unreadable.is_empty()).collect();
        for gone in &moves.gone {
            let Ok(plan) = self.plan(&old.project, &moves.targets[gone.to].plan.name) else { continue };
            for step in &gone.steps {
                for it in made.iter().filter(|it| step.is(&it.note.step)) {
                    let (name, key) = (plan.name.clone(), now_at(&plan, step));
                    self.change_page(&old.project, &it.id, |note| (note.plan, note.step) = (name, key))?;
                }
            }
        }
        Ok(())
    }
}

/// What the step goes by in the plan that has it now.
fn now_at(plan: &ListedPlan, step: &Step) -> String {
    plan.step(&step.key).map_or(&step.key, |step| &step.key).clone()
}

#[cfg(test)]
#[path = "plan_move_tests.rs"]
mod tests;
