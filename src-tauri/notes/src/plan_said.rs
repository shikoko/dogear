//! What you say at the steps of a test plan: done, wrong or an answer. It's kept beside the plan, and if a step checks a
//! note, it's the note's answer too.

use chrono::{DateTime, Local};

use crate::error::{Error, Result};
use crate::note::{Note, Status};
use crate::plan::Step;
use crate::plan_answers::{Answer, Answers, Verdict, answer_of, is_same};
use crate::plan_noted::both;
use crate::plans::ListedPlan;
use crate::store::{Listed, Store, read as read_note, write_whole};
use crate::who::known;

/// Where what's wrong at a step was written down.
pub enum Wrong {
    New(Box<Listed>),
    /// The id of the note the step checks.
    SentBack(String),
}

impl Store {
    /// Writes down which step each answer is for now, if the agent wrote one in another way.
    pub(crate) fn settle(&self, plan: &ListedPlan) -> Result<()> {
        if plan.moved { self.change_answers(plan, |_| ()) } else { Ok(()) }
    }

    /// Changes your answers to a plan, and gives it as it is after.
    pub(crate) fn change_answers(&self, plan: &ListedPlan, change: impl FnOnce(&mut Answers)) -> Result<()> {
        let _turn = self.turn_to_answer();
        self.write_answers(plan, change)
    }

    /// The same, for whoever has the turn already.
    pub(crate) fn write_answers(&self, plan: &ListedPlan, change: impl FnOnce(&mut Answers)) -> Result<()> {
        let mut answers = self.given(plan)?;
        if !plan.ended {
            answers.ended = None;
        }
        change(&mut answers);
        answers.turn_back();
        if answers.has_each() && answers.asked.is_empty() {
            // Somebody who comes later doesn't hold it up.
            answers.asked = self.who(&plan.project).members().iter().map(|it| it.number).collect();
        }
        write_whole(&plan.file.with_extension("json"), &serde_json::to_vec_pretty(&answers)?)?;
        // What you said is safe, whether this works or not.
        self.keep_results(plan)
    }

    /// Your answers as they're kept, each under the key that its step has now.
    pub(crate) fn given(&self, plan: &ListedPlan) -> Result<Answers> {
        let kept = plan.file.with_extension("json");
        // A file that's there and can't be read is never written over.
        let mut answers = if kept.exists() { Answers::read(&kept)? } else { Answers::default() };
        if plan.each.is_some() {
            answers.turn_to(known(self.who(&plan.project).me));
        }
        answers.follow(&plan.plan, |id| self.note_of(&plan.project, id));
        Ok(answers)
    }

    /// Your answers, with the ones you gave by answering a note: whoever reads them may not have that note.
    pub fn answers_as_given(&self, plan: &ListedPlan) -> Option<String> {
        let mut answers = self.given(plan).unwrap_or_default();
        answers.steps.extend(plan.answers.clone());
        answers.turn_back();
        (answers != Answers::default()).then(|| serde_json::to_string(&answers).ok()).flatten()
    }

    /// Goes to a step. Empty for the page about the plan, the first step that's left, or the end.
    pub fn go_to_step(&self, project: &str, name: &str, key: &str) -> Result<()> {
        let plan = self.plan(project, name)?;
        self.change_answers(&plan, |answers| {
            answers.go_to(key.to_string());
            if !key.is_empty() {
                answers.begin(&plan.plan.version);
            }
        })
    }

    /// Answers a step, or takes the answer back, and goes on to the next one if `go_on`. If the step checks a note that
    /// waits for your answer, it's the note's answer too.
    pub fn answer_step(
        &self,
        project: &str,
        name: &str,
        key: &str,
        answer: Option<(Verdict, &str)>,
        go_on: bool,
    ) -> Result<()> {
        self.answer(project, name, key, answer.map(|(verdict, text)| (verdict, text, "")), go_on)
    }

    /// The same, with the note you made there that says what's wrong, if there is one.
    pub(crate) fn answer(
        &self,
        project: &str,
        name: &str,
        key: &str,
        answer: Option<(Verdict, &str, &str)>,
        go_on: bool,
    ) -> Result<()> {
        let mut plan = self.plan(project, name)?;
        let step = plan.step(key).cloned().ok_or_else(|| Error::said("That step isn't in the plan any more."))?;
        let key = step.key.as_str();
        // Before the note it checks changes, because an answer can be found by its note.
        self.settle(&plan)?;
        let others = self.others_to_check(&plan, &step);
        let is_fixed = answer.is_some_and(|(verdict, ..)| verdict == Verdict::Done);
        if is_fixed
            && !others.is_empty()
            && self.note_of(project, &step.note).is_some_and(|it| it.status == Status::Check)
        {
            // You haven't looked at the fixes of the other notes you made there, so you stay at the step.
            self.close(project, &step.note)?;
            return self.change_answers(&plan, |answers| {
                answers.go_to(key.to_string());
                answers.begin(&plan.plan.version);
            });
        }
        let (mut tries, for_note) = (0, answer.map(|(verdict, text, _)| (verdict, text)));
        if plan.each.is_some() {
            tries = self.answer_note_with_others(&plan, &step, for_note)?;
        } else if self.folder(project, &step.note).is_ok() {
            self.answer_note(project, &step.note, for_note)?;
        }
        let test_again = plan.before.contains_key(key);
        let by = self.who(project).me;
        let at = if by == 0 { String::new() } else { Local::now().to_rfc3339() };
        // Only which step is next depends on this one.
        match answer {
            Some((verdict, text, _)) => {
                plan.answers.insert(key.to_string(), Answer { verdict, text: text.into(), ..Answer::default() });
            }
            None => drop(plan.answers.remove(key)),
        }
        self.change_answers(&plan, |answers| {
            let on = if go_on { plan.next(key) } else { answers.on.clone() };
            answers.go_to(on);
            answers.begin(&plan.plan.version);
            let last = answers.steps.remove(key);
            let noted = answers.noted.remove(key).unwrap_or_default();
            // What somebody else said there stays under it.
            let is_anothers = last.as_ref().is_some_and(|last| by != 0 && known(last.by) != by);
            let mut last = last.unwrap_or_default();
            let mut before = std::mem::take(&mut last.before);
            let had: Vec<_> = last.its_notes().cloned().collect();
            let new = answer.map(|(verdict, text, note)| {
                let checks = Some(&step.note).filter(|note| had.contains(note));
                let note = checks.filter(|_| test_again).map_or(note, String::as_str);
                let note = if note.is_empty() { last.note.clone() } else { note.to_string() };
                // What you said the time before was in the older ones. If the fix of one didn't do it, that one is wrong
                // again, and you haven't looked at the others.
                let still = if verdict == Verdict::Wrong { both(checks.cloned(), others) } else { Vec::new() };
                let notes = both(if test_again { still } else { had.clone() }, noted.clone());
                if test_again || is_anothers {
                    before.push(last);
                }
                let (text, version) = (text.trim().to_string(), plan.plan.version.clone());
                let before = std::mem::take(&mut before);
                let again = step.again.clone();
                let new = Answer { verdict, text, by, at, note, again, version, tries, before, ..Answer::default() };
                new.with_notes(notes)
            });
            // Taken back, it says again what you said the time before, and the step is as open as it was. The notes you made
            // there since are still about it.
            if new.is_none() {
                let is_older = |id: &String| before.last().is_some_and(|last| last.its_notes().any(|its| its == id));
                answers.note_there(key, both(had.into_iter().filter(|id| !is_older(id)), noted));
            }
            let new = new.or_else(|| before.pop().map(|last| Answer { before, ..last }));
            new.map(|new| answers.steps.insert(key.to_string(), new));
        })
    }

    /// The same answer for several notes of a step, or only for the step itself. The plan goes on after the last one.
    pub fn answer_steps(
        &self,
        project: &str,
        name: &str,
        keys: &[String],
        answer: Option<(Verdict, &str)>,
        go_on: bool,
    ) -> Result<()> {
        let last = keys.len().saturating_sub(1);
        keys.iter()
            .enumerate()
            .try_for_each(|(at, key)| self.answer_step(project, name, key, answer, go_on && at == last))
    }

    pub(crate) fn answer_note(&self, project: &str, id: &str, answer: Option<(Verdict, &str)>) -> Result<()> {
        let note = read_note(&self.folder(project, id)?)?;
        let answered = answer_of(&note);
        let same = answer.zip(answered).is_some_and(|((verdict, text), it)| is_same((verdict, text.trim()), it));
        // One that's with Claude, or that Claude never had, isn't waiting for an answer.
        if same || (answered.is_none() && note.status != Status::Check) {
            return Ok(());
        }
        if answered.is_some() {
            self.check_again(project, id)?;
        }
        match answer {
            Some((Verdict::Done, _)) => self.close(project, id),
            Some((Verdict::Wrong, text)) => self.send_back(project, id, text.trim()),
            Some((Verdict::Skipped, _)) | None => Ok(()),
        }
    }

    /// The note this step checks, if it can be sent back with what's wrong now.
    pub fn note_to_send_back(&self, project: &str, step: &Step) -> Option<String> {
        let note = self.note_of(project, &step.note)?;
        (note.status == Status::Check || answer_of(&note).is_some()).then(|| step.note.clone())
    }

    /// Says what's wrong at a step. If the step checks a note, that one is sent back and its id returned. If not, this is
    /// a new note.
    pub fn wrong_at(&self, project: &str, name: &str, key: &str, note: &Note, now: DateTime<Local>) -> Result<Wrong> {
        let plan = self.plan(project, name)?;
        let step = plan.step(key).ok_or_else(|| Error::said("That step isn't in the plan any more."))?;
        if let Some(id) = self.note_to_send_back(project, step) {
            self.answer_step(project, name, key, Some((Verdict::Wrong, &note.text)), true)?;
            if note.saving {
                // What you said is there, whether this works or not.
                let _ = self.change(project, &id, |it| it.saving = true);
            }
            return Ok(Wrong::SentBack(id));
        }
        let made = self.note_at(project, name, &step.key, note, now)?;
        // The words are safe in the note, which also says which step they're about.
        let _ = self.wrong_as_noted(project, name, key);
        Ok(Wrong::New(Box::new(made)))
    }

    /// The results were copied for the agent, with these notes, which are Claude's from now on.
    pub fn told_results(&self, project: &str, name: &str, notes: &[String]) -> Result<()> {
        for id in notes {
            self.give(project, id)?;
        }
        let plan = self.plan(project, name)?;
        self.change_answers(&plan, |answers| {
            // The ones you gave by answering a note are written down now, too.
            answers.steps.extend(plan.answers.clone());
            answers.for_each(|answers| answers.steps.values_mut().for_each(|answer| answer.told = true));
        })
    }
}
