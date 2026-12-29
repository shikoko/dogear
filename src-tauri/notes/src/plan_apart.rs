//! Where people don't agree on a test plan that everyone tests (plan_each.rs): one says done, and another wrong. One of you
//! chooses which answer counts. The agent reads them all.

use chrono::Local;

use crate::error::{Error, Result};
use crate::plan::Step;
use crate::plan_answers::{Answer, Answers, Verdict};
use crate::plan_each::{Chosen, time};
use crate::plans::ListedPlan;
use crate::store::Store;
use crate::who::{Who, known};

/// The two of them don't go together. What you'd write differs between any two people, so words alone don't count.
fn is_apart(step: &Step, one: &Answer, other: &Answer) -> bool {
    let of = |answer: &Answer| {
        (answer.verdict, if step.asks.is_empty() { String::new() } else { answer.text.to_lowercase() })
    };
    ![one, other].iter().any(|it| it.verdict == Verdict::Skipped) && of(one) != of(other)
}

impl ListedPlan {
    /// Finds out how far everyone is, and where you don't agree.
    pub(crate) fn compare(&mut self, answers: &Answers, who: &Who) {
        let Some(mut each) = self.each.take() else { return };
        for other in &mut each.others {
            let theirs = self.seen_by(other, who);
            (other.left, other.of) = (theirs.left(), theirs.once_each().count());
        }
        for step in self.plan.steps() {
            let all = [&self.answers].into_iter().chain(each.others.iter().map(|other| &other.answers));
            let said: Vec<_> = all.filter_map(|answers| answers.get(&step.key)).collect();
            if !said.iter().any(|one| said.iter().any(|other| is_apart(step, one, other))) {
                continue;
            }
            each.apart.push(step.key.clone());
            // Whoever answers after somebody chose has something new to say.
            let last = said.iter().filter_map(|said| time(&said.at)).max();
            let chosen = answers.chosen.get(&step.key).filter(|chosen| time(&chosen.at) >= last);
            each.chosen.extend(chosen.map(|chosen| (step.key.clone(), chosen.clone())));
        }
        self.each = Some(each);
    }

    /// Something is wrong at this step, for whoever counts there.
    pub(crate) fn is_wrong(&self, key: &str) -> bool {
        let is_wrong = |answer: Option<&Answer>| answer.is_some_and(|answer| answer.verdict == Verdict::Wrong);
        match self.each.as_ref().and_then(|each| each.chosen.get(key)) {
            Some(chosen) => is_wrong(self.answer_from(chosen.person, key)),
            None => {
                is_wrong(self.answers.get(key)) || self.others().iter().any(|other| is_wrong(other.answers.get(key)))
            }
        }
    }

    /// What this person says at a step.
    fn answer_from(&self, person: u32, key: &str) -> Option<&Answer> {
        let other = self.others().iter().find(|other| other.who.number == person);
        other.map_or(&self.answers, |other| &other.answers).get(key)
    }
}

impl Store {
    /// Whose answer counts at a step that you don't agree on. If it checks a note, that's what happens to the note, too.
    pub fn choose_answer(&self, project: &str, name: &str, key: &str, person: u32) -> Result<()> {
        let plan = self.plan(project, name)?;
        let by = self.who(project).me;
        let step = plan.step(key).ok_or_else(|| Error::said("That step isn't in the plan any more."))?;
        let is_there = person == known(by) || plan.others().iter().any(|other| other.who.number == person);
        let Some(answer) = plan.answer_from(person, &step.key).filter(|_| is_there) else {
            return Err(Error::said("They haven't answered that step."));
        };
        if plan.has_note_for_all(step) {
            self.answer_note(project, &step.note, Some((answer.verdict, &answer.text)))?;
            // It's their answer, and not a new one of yours.
            self.change(project, &step.note, |note| {
                note.moved.iter_mut().last().into_iter().for_each(|it| it.by = person)
            })?;
        }
        let at = Local::now().to_rfc3339();
        self.change_answers(&plan, |answers| {
            answers.chosen.insert(step.key.clone(), Chosen { person, by, at });
        })
    }
}
