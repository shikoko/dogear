//! A step that checks several notes. For you it's one step: it's shown, counted and done once. Each of its notes still has
//! an answer of its own, so that any one of them can be still wrong. So it's kept as one step for each note, one after
//! another (plan_step.rs), and this puts them together.

use crate::plan::{Plan, Section, Step};
use crate::plans::ListedPlan;

impl Step {
    /// It's the one to count. The others are for more notes of the same step.
    pub(crate) fn is_first(&self) -> bool {
        self.turn <= 1
    }

    /// Both are for notes of the same step, or they're the same one.
    fn is_beside(&self, other: &Self) -> bool {
        self.key == other.key || (self.of > 1 && other.of > 1 && self.lines == other.lines)
    }
}

impl Plan {
    /// How many steps there are, whether or not they count.
    pub(crate) fn count(&self) -> usize {
        self.steps().filter(|step| step.is_first()).count()
    }
}

impl ListedPlan {
    /// The steps that count, each once.
    pub(crate) fn once_each(&self) -> impl DoubleEndedIterator<Item = &Step> {
        self.steps().filter(|step| step.is_first())
    }

    /// The same step for each of its notes, in order. Only itself if it doesn't check several.
    pub(crate) fn for_each_note<'a>(&'a self, step: &'a Step) -> impl Iterator<Item = &'a Step> {
        self.plan.steps().filter(move |it| it.is_beside(step))
    }

    /// The notes that the step with this key checks, if there are several.
    pub fn notes_at(&self, key: &str) -> Vec<String> {
        let step = self.step(key).filter(|step| step.of > 1);
        step.into_iter().flat_map(|step| self.for_each_note(step)).map(|step| step.note.clone()).collect()
    }

    /// It has an answer, and so has every other note it checks.
    pub(crate) fn is_answered(&self, step: &Step) -> bool {
        self.for_each_note(step).all(|it| self.answers.contains_key(&it.key))
    }

    /// How many steps are left to do.
    pub(crate) fn left(&self) -> usize {
        self.once_each().filter(|step| !self.is_answered(step)).count()
    }

    /// How many steps of a section there are.
    pub(crate) fn count_in(&self, section: &Section) -> usize {
        self.steps_in(section).iter().filter(|step| step.is_first()).count()
    }

    /// The first without an answer: the step's next note, or one before it, then a step after it, or else the first of all.
    /// Empty if there's none left. On the way there you also come to a step that somebody else does.
    pub(crate) fn next(&self, key: &str) -> String {
        let is_open = |step: &&Step| !self.answers.contains_key(&step.key) && self.is_needed(step);
        let left = |step: &&Step| is_open(step) && self.counts(step);
        let on = self.plan.steps().find(|step| step.key == key);
        let notes: Vec<_> = on.into_iter().flat_map(|step| self.for_each_note(step)).collect();
        let (before, after) = notes.split_at(notes.iter().position(|step| step.key == key).unwrap_or_default());
        let beside = after.iter().skip(1).chain(before).copied().find(left);
        let later = || self.plan.steps().skip_while(|step| step.key != key).skip(1).find(is_open);
        let found = beside.or_else(later).or_else(|| self.plan.steps().find(left));
        found.map(|step| step.key.clone()).unwrap_or_default()
    }

    /// "Step 10 of 13". Empty for one that isn't yours.
    pub fn place(&self, key: &str) -> String {
        let on = self.steps().find(|step| step.key == key);
        let at = on.and_then(|on| self.once_each().position(|step| step.is_beside(on)));
        at.map(|at| format!("Step {} of {}", at + 1, self.once_each().count())).unwrap_or_default()
    }

    /// The same, with which of its notes this is if it checks several: "Step 10 of 13, note 2 of 3"
    pub fn place_of_note(&self, key: &str) -> String {
        let step = self.steps().find(|step| step.key == key && step.of > 1);
        let note = step.map(|step| format!(", note {} of {}", step.turn, step.of));
        self.place(key) + &note.unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "plan_shared_tests.rs"]
mod tests;
