//! The notes you make at a step of a test plan while you're testing it. There can be several, and once there are any, the
//! step can be wrong without you saying why again. They're kept with your answers, so that nothing has to look through all
//! the notes to find them. A note about something else says which plan you were testing, and no step.

use std::collections::{BTreeMap, HashSet};

use chrono::{DateTime, Local};

use crate::error::{Error, Result};
use crate::note::{Note, Status};
use crate::plan::Step;
use crate::plan_answers::{Answer, Answers, Verdict};
use crate::plans::ListedPlan;
use crate::store::{Listed, Store};

/// The notes made at each step that has no answer, by the step's key, the oldest first.
pub(crate) type Noted = BTreeMap<String, Vec<String>>;

impl Answer {
    /// The notes you made there for this answer, the oldest first.
    pub(crate) fn its_notes(&self) -> impl Iterator<Item = &String> {
        let only = Some(&self.note).filter(|note| self.notes.is_empty() && !note.is_empty());
        self.notes.iter().chain(only)
    }

    /// Only what `note` doesn't say already is written down.
    pub(crate) fn with_notes(self, notes: Vec<String>) -> Self {
        let notes = if notes.iter().eq([&self.note]) { Vec::new() } else { notes };
        Self { notes, ..self }
    }
}

/// The first ones, and the others that aren't among them.
pub(crate) fn both(first: impl IntoIterator<Item = String>, others: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut there = HashSet::new();
    first.into_iter().chain(others).filter(|id| there.insert(id.clone())).collect()
}

impl Answers {
    /// These were made at a step, too, and it has no answer for now.
    pub(crate) fn note_there(&mut self, key: &str, notes: Vec<String>) {
        if !notes.is_empty() {
            let there = self.noted.remove(key).unwrap_or_default();
            self.noted.insert(key.to_string(), both(there, notes));
        }
    }

    /// The notes made there that count now, for each of the plan's steps.
    pub(crate) fn noted_at(&self, step: &Step, stands: bool) -> Vec<String> {
        let own = self.steps.get(&step.key).filter(|_| stands).into_iter().flat_map(Answer::its_notes);
        both(own.cloned(), self.noted.get(&step.key).into_iter().flatten().cloned())
    }
}

impl Store {
    /// The note a step checks from now on, of the ones you made there when it was wrong. While any of them is still to be
    /// fixed it's that one, so the step stays wrong. Then it's one whose fix you haven't looked at, and after that the next.
    pub(crate) fn note_to_check(&self, project: &str, step: &Step, said: &Answer) -> String {
        if said.verdict != Verdict::Wrong || said.notes.len() < 2 {
            return said.note.clone();
        }
        let notes: Vec<_> = said.its_notes().filter_map(|id| Some((id, self.note_of(project, id)?))).collect();
        let to_do =
            notes.iter().find(|(_, note)| note.is_to_do() && (step.again.is_empty() || said.again == step.again));
        let found = to_do.or_else(|| notes.iter().find(|(_, note)| note.status == Status::Check));
        found.map_or(&said.note, |(id, _)| id).clone()
    }

    /// The ones you made there whose fix you haven't looked at, but for the one that the step checks now.
    pub(crate) fn others_to_check(&self, plan: &ListedPlan, step: &Step) -> Vec<String> {
        let said = plan.answers.get(&step.key).or_else(|| plan.before.get(&step.key));
        let is_there = |said: &&Answer| said.verdict == Verdict::Wrong && said.its_notes().any(|id| *id == step.note);
        let notes = said.filter(is_there).into_iter().flat_map(Answer::its_notes).filter(|id| **id != step.note);
        let is_to_check = |id: &&String| self.note_of(&plan.project, id).is_some_and(|it| it.status == Status::Check);
        notes.filter(is_to_check).cloned().collect()
    }

    /// Makes a note about a step. It doesn't answer the step.
    pub fn note_at(&self, project: &str, name: &str, key: &str, note: &Note, now: DateTime<Local>) -> Result<Listed> {
        // The words come first, and they also say which step they're about.
        let note = Note { plan: name.to_string(), step: key.to_string(), ..note.clone() };
        let made = self.create(project, &note, now)?;
        let _ = self.count_at(project, name, key, &made.id);
        Ok(made)
    }

    fn count_at(&self, project: &str, name: &str, key: &str, id: &str) -> Result<()> {
        let plan = self.plan(project, name)?;
        let Some(key) = plan.step(key).map(|step| step.key.as_str()) else { return Ok(()) };
        let stands = plan.answers.contains_key(key);
        self.change_answers(&plan, |answers| {
            let Some(said) = answers.steps.get_mut(key).filter(|_| stands) else {
                return answers.note_there(key, vec![id.to_string()]);
            };
            let had: Vec<_> = said.its_notes().cloned().collect();
            let now = both(had.iter().cloned(), [id.to_string()]);
            if said.verdict == Verdict::Wrong && !had.is_empty() && said.text == self.in_your_words(project, &had, None)
            {
                said.text = self.in_your_words(project, &now, None);
            }
            *said = Answer { told: false, ..std::mem::take(said) }.with_notes(now);
        })
    }

    /// Says that a step is wrong, with the notes you made there. They say why.
    pub fn wrong_as_noted(&self, project: &str, name: &str, key: &str) -> Result<()> {
        let plan = self.plan(project, name)?;
        let step = plan.step(key).ok_or_else(|| Error::said("That step isn't in the plan any more."))?;
        let is_to_do = |id: &&String| self.note_of(project, id).is_some_and(|note| note.is_to_do());
        let notes: Vec<_> = plan.noted.get(&step.key).into_iter().flatten().filter(is_to_do).cloned().collect();
        let Some(first) = notes.first() else { return Err(Error::said("Type what's wrong first.")) };
        let text = self.in_your_words(project, &notes, None);
        self.answer(project, name, &step.key, Some((Verdict::Wrong, &text, first)), true)
    }

    /// What these notes say, each on a line of its own. `before` is what one of them said until now.
    pub(crate) fn in_your_words(&self, project: &str, notes: &[String], before: Option<(&str, &str)>) -> String {
        let words = |id: &String| match before.filter(|(its, _)| its == id) {
            Some((_, text)) => Some(text.to_string()),
            None => self.note_of(project, id).map(|note| note.text),
        };
        let words: Vec<_> = notes.iter().filter_map(words).map(|text| text.trim().to_string()).collect();
        words.join("\n")
    }
}

#[cfg(test)]
#[path = "plan_noted_tests.rs"]
mod tests;
