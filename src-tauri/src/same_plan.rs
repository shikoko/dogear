//! The small box over the app and the notebook show the same test plan. Going to another plan or step in one of them takes
//! the other one along.

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::note_box::{OPENED, Wanted};
use crate::pending::{OnStep, Pending};
use crate::plans::ListedPlan;
use crate::state::{CHANGED, Dogear};
use crate::step_box;
use crate::turns::lock;
use crate::windows;

/// The last plan that the small box went to before the notebook did, so that the notebook goes along.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct InBox {
    project: String,
    plan: String,
    /// One more each time.
    times: u32,
}

/// The plan you're on.
#[derive(Debug, Default)]
pub struct SamePlan {
    /// The project and the name of the one that either window went to last.
    on: (String, String),
    /// The one that the small box showed last, and the number of the box. You know its step, even if you haven't begun.
    shown: (i64, (String, String)),
    in_box: InBox,
}

impl SamePlan {
    /// The small box goes to this plan. True if the notebook has to hear of it.
    pub fn box_went(&mut self, project: &str, plan: &str) -> bool {
        let to = (project.to_string(), plan.to_string());
        if self.on == to {
            return false;
        }
        self.in_box = InBox { project: project.into(), plan: plan.into(), times: self.in_box.times + 1 };
        self.on = to;
        true
    }

    /// The small box shows this plan. It reads it many times, and only the first one is news: the notebook may have gone on to
    /// one that the box doesn't show.
    fn box_shows(&mut self, number: i64, project: &str, plan: &str) -> bool {
        let now = (number, (project.to_string(), plan.to_string()));
        std::mem::replace(&mut self.shown, now.clone()) != now && self.box_went(project, plan)
    }

    pub fn was_shown(&self, step: &OnStep) -> bool {
        step.is_in(&self.shown.1)
    }

    pub fn in_box(&self) -> InBox {
        self.in_box.clone()
    }
}

/// The shortcut would show it too: it isn't over, and it's yours to test.
fn is_yours(plan: &ListedPlan) -> bool {
    plan.is_live() && !plan.is_taken() && !plan.is_waiting()
}

/// The small box shows the plan from now on, if it's one for it. It stays with its own app's plans while it has one of them.
fn take_along(pending: &mut Pending, plan: ListedPlan) {
    let is_its = |project: &String| pending.project.as_ref() == Some(project);
    let Some(step) = pending.step.as_ref() else { return };
    let is_same = (&step.project, &step.plan) == (&plan.project, &plan.name);
    if !is_same && is_yours(&plan) && (is_its(&plan.project) || !is_its(&step.project)) {
        (pending.step, pending.offline) = (Some(OnStep::of(plan)), false);
    }
}

/// The small box showed a step.
pub fn shown(app: &AppHandle, dogear: &Dogear, number: i64, plan: &ListedPlan) {
    if lock(&dogear.same_plan).box_shows(number, &plan.project, &plan.name) {
        let _ = app.emit_to(windows::NOTEBOOK, CHANGED, ());
    }
}

/// You went to a step of this plan, or answered one. The small box reads its own by itself.
pub fn went(window: &WebviewWindow, dogear: &Dogear, project: &str, name: &str) {
    if window.label() == windows::NOTE {
        return;
    }
    let Ok(plan) = dogear.store.plan(project, name) else { return };
    if is_yours(&plan) {
        lock(&dogear.same_plan).on = (project.into(), name.into());
    }
    tell_box(window.app_handle(), dogear, |pending| take_along(pending, plan));
}

/// Something about the plans or the notes changed, so the small box reads its step again.
pub fn read_again(app: &AppHandle, dogear: &Dogear) {
    tell_box(app, dogear, |_| ());
}

/// Does this to the small box, if it shows a step, and has it read that. While Dogear goes through a plan by itself, the box
/// stays at the step that's for.
fn tell_box(app: &AppHandle, dogear: &Dogear, does: impl FnOnce(&mut Pending)) {
    if dogear.alone.is_on() {
        return;
    }
    let is_step = |pending: &&mut Pending| pending.showing() == Some(Wanted::Plan);
    let shows = lock(&dogear.pending).as_mut().filter(is_step).and_then(|pending| {
        does(pending);
        Some((pending.number, pending.step.clone()?))
    });
    let Some((number, step)) = shows else { return };
    if dogear.store.plan(&step.project, &step.plan).is_ok() {
        let _ = app.emit_to(windows::NOTE, OPENED, ());
    } else {
        // You deleted its plan. There may be another one to test.
        step_box::check(app, number);
    }
}

/// You were typing a note, and the notebook can have gone on to another plan meanwhile.
pub fn back_in_box(dogear: &Dogear) {
    let (project, name) = lock(&dogear.same_plan).on.clone();
    let Ok(plan) = dogear.store.plan(&project, &name) else { return };
    if let Some(pending) = lock(&dogear.pending).as_mut().filter(|_| !dogear.alone.is_on()) {
        take_along(pending, plan);
    }
}

#[cfg(test)]
#[path = "same_plan_tests.rs"]
mod tests;
