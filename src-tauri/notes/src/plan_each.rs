//! A test plan that everyone in a shared project answers for themselves, as for how a walk looks. Each person's answers are
//! apart in its file. Whoever looks at the plan has their own where the answers of any other plan are, so that everything
//! that reads or answers a plan works the same. plan_apart.rs has what you don't agree on.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, FixedOffset, Local};
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::note::{Note, Status};
use crate::plan::{Plan, Step};
use crate::plan_answers::{self, Answer, Answers, Verdict, answer_of};
use crate::plan_noted::Noted;
use crate::plans::ListedPlan;
use crate::store::Store;
use crate::who::{Somebody, Who, known};

/// What one person said, and where they are in the plan.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Own {
    pub(crate) on: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) went: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) begun: Option<String>,
    pub(crate) steps: BTreeMap<String, Answer>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) noted: Noted,
}

/// Whose answer counts at a step, and who said so.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Chosen {
    pub person: u32,
    pub by: u32,
    pub at: String,
}

/// Somebody else who tests the plan.
#[derive(Clone, Debug, Serialize)]
pub struct Other {
    #[serde(flatten)]
    pub who: Somebody,
    pub answers: BTreeMap<String, Answer>,
    /// How many steps they still have to do, and of how many.
    pub left: usize,
    pub of: usize,
    /// The plan isn't finished without them. Not so for one who came later, or who left.
    pub asked: bool,
    #[serde(skip)]
    on: String,
    #[serde(skip)]
    begun: bool,
}

/// What a plan for everyone has that others don't.
#[derive(Clone, Debug, Serialize)]
pub struct Each {
    pub others: Vec<Other>,
    /// You were there when it began, so it isn't finished without you.
    pub asked: bool,
    /// The steps that you don't agree on, by their keys.
    pub apart: Vec<String>,
    /// Whose answer counts there, where somebody chose.
    pub chosen: BTreeMap<String, Chosen>,
}

pub(crate) fn time(at: &str) -> Option<DateTime<FixedOffset>> {
    DateTime::parse_from_rfc3339(at).ok()
}

/// How many fixes of the note didn't do it before the one that an answer is about now.
fn tries(note: &Note) -> usize {
    let is_back = note.status == Status::Claude && note.fix.is_empty();
    note.still_wrong.len().saturating_sub(usize::from(is_back))
}

/// What one person's answer is worth now. The note that the step checks can have been fixed again since, and they can have
/// answered it somewhere else.
pub(crate) fn stands(person: u32, step: &Step, said: Option<&Answer>, note: Option<&Note>) -> Option<Answer> {
    let is_again = |said: &&Answer| !step.again.is_empty() && said.again != step.again;
    let is_older = |said: &&Answer| {
        note.is_some_and(|note| matches!(note.status, Status::Check | Status::Fixed) && said.tries != tries(note))
    };
    let said = said.filter(|said| !is_again(said) && !is_older(said));
    let elsewhere = note.and_then(|note| {
        let moved = note.moved.last().filter(|moved| known(moved.by) == person)?;
        let is_newer = said.is_none_or(|said| time(&said.at) < time(&moved.at));
        let (verdict, text) = answer_of(note).filter(|_| is_newer)?;
        let (text, at) = (text.to_string(), moved.at.clone());
        Some(Answer {
            verdict,
            text,
            by: person,
            at,
            tries: tries(note),
            told: false,
            ..said.cloned().unwrap_or_default()
        })
    });
    elsewhere.or_else(|| said.cloned()).filter(|answer| step.is_answered_by(answer.verdict, &answer.text))
}

impl Answers {
    /// Somebody answered it for themselves.
    pub(crate) fn has_each(&self) -> bool {
        self.each.values().any(|own| !own.steps.is_empty())
    }

    /// Puts what this person said where the answers of any other plan are. Answers from before it was for everyone go to
    /// whoever gave them.
    pub(crate) fn turn_to(&mut self, person: u32) {
        self.turn_back();
        for (key, said) in std::mem::take(&mut self.steps) {
            self.each.entry(known(said.by)).or_default().steps.entry(key).or_insert(said);
        }
        let own = self.each.remove(&person).unwrap_or_default();
        let noted = std::mem::replace(&mut self.noted, own.noted);
        noted.into_iter().for_each(|(key, notes)| self.note_there(&key, notes));
        (self.on, self.went, self.begun) = (own.on, own.went, own.begun);
        self.steps = own.steps;
        self.whose = person;
    }

    /// Everyone's answers are apart again, as they're kept.
    pub(crate) fn turn_back(&mut self) {
        let person = std::mem::take(&mut self.whose);
        if person == 0 {
            return;
        }
        let own = Own {
            on: std::mem::take(&mut self.on),
            went: std::mem::take(&mut self.went),
            begun: self.begun.take(),
            steps: std::mem::take(&mut self.steps),
            noted: std::mem::take(&mut self.noted),
        };
        if own != Own::default() {
            self.each.insert(person, own);
        }
    }

    /// Does the same with everyone's answers, each where those of any other plan are.
    pub(crate) fn for_each(&mut self, mut change: impl FnMut(&mut Self)) {
        change(self);
        for person in self.each.keys().copied().collect::<Vec<_>>() {
            self.swap(person);
            change(self);
            self.swap(person);
        }
    }

    fn swap(&mut self, person: u32) {
        if let Some(own) = self.each.get_mut(&person) {
            std::mem::swap(&mut self.steps, &mut own.steps);
            std::mem::swap(&mut self.noted, &mut own.noted);
            std::mem::swap(&mut self.on, &mut own.on);
        }
    }
}

impl Each {
    /// `plan` still has the notes that the agent wrote in it, and not the ones that you made at its steps.
    pub(crate) fn others(store: &Store, project: &str, plan: &Plan, answers: &Answers, who: &Who) -> Self {
        let members: BTreeSet<u32> = who.members().iter().map(|it| it.number).collect();
        let is_asked =
            |person: &u32| members.contains(person) && (answers.asked.is_empty() || answers.asked.contains(person));
        let said = answers.each.iter().filter(|(_, own)| !own.steps.is_empty()).map(|(person, _)| *person);
        let people: BTreeSet<u32> =
            members.iter().copied().chain(said).filter(|person| *person != answers.whose).collect();
        let none = Own::default();
        let other = |number: u32| {
            let own = answers.each.get(&number).unwrap_or(&none);
            let stand = |step: &Step| {
                let said = own.steps.get(&step.key);
                let own = said.filter(|_| step.note.is_empty()).map(|said| store.note_to_check(project, step, said));
                let note = store.note_of(project, own.as_ref().unwrap_or(&step.note));
                let answer = if step.note.is_empty() {
                    plan_answers::stands(step, said, note.as_ref())
                } else {
                    stands(number, step, said, note.as_ref())
                };
                Some((step.key.clone(), answer?))
            };
            let name = who.name(number).unwrap_or("Somebody else").to_string();
            Other {
                who: Somebody { number, name },
                answers: plan.steps().filter_map(stand).collect(),
                left: 0,
                of: 0,
                asked: is_asked(&number),
                on: own.on.clone(),
                begun: own.begun.as_ref().is_some_and(|begun| *begun == plan.version),
            }
        };
        let others = people.into_iter().map(other).collect();
        Self {
            others,
            asked: members.is_empty() || is_asked(&answers.whose),
            apart: Vec::new(),
            chosen: BTreeMap::new(),
        }
    }
}

impl ListedPlan {
    /// The plan as one of the others sees it.
    pub(crate) fn seen_by(&self, other: &Other, who: &Who) -> Self {
        let mut plan = self.clone();
        plan.each = None;
        (plan.answers, plan.before) = (other.answers.clone(), BTreeMap::new());
        (plan.on, plan.begun) = (other.on.clone(), other.begun);
        plan.for_git = who.for_git_of(other.who.number);
        plan
    }

    pub(crate) fn others(&self) -> &[Other] {
        self.each.as_ref().map_or(&[], |each| &each.others)
    }

    /// Nobody who tests it has anything left to do, and where you didn't agree somebody chose.
    pub(crate) fn is_finished(&self) -> bool {
        let yours = self.left() == 0;
        self.each.as_ref().map_or(yours, |each| {
            let all = (yours || !each.asked) && each.others.iter().all(|other| other.left == 0 || !other.asked);
            all && each.apart.iter().all(|key| each.chosen.contains_key(key))
        })
    }

    /// There's nothing for you to do in it now, as the others aren't finished.
    pub(crate) fn waits_for_others(&self) -> bool {
        self.left() == 0 && self.others().iter().any(|other| other.asked && other.left > 0)
    }

    /// You, or anyone else, answered something in it.
    pub(crate) fn has_answers(&self) -> bool {
        !self.answers.is_empty() || self.others().iter().any(|other| !other.answers.is_empty())
    }

    /// Everything that was said in it now, by anyone.
    pub(crate) fn all_answers(&self) -> impl Iterator<Item = &Answer> {
        let own = self.steps().filter_map(|step| self.answers.get(&step.key));
        own.chain(self.others().iter().flat_map(|other| other.answers.values()))
    }

    /// The agent said which note this step checks. If not, it can be one that you made there, and that's only yours.
    pub(crate) fn has_note_for_all(&self, step: &Step) -> bool {
        let yours = self.answers.get(&step.key).or_else(|| self.before.get(&step.key));
        !step.note.is_empty() && yours.is_none_or(|said| said.its_notes().all(|id| *id != step.note))
    }

    /// What the others say about the note that this step checks: that something's wrong, or only that it's fixed.
    fn others_say(&self, key: &str) -> Option<Verdict> {
        let said: Vec<_> = self.others().iter().filter_map(|other| Some(other.answers.get(key)?.verdict)).collect();
        [Verdict::Wrong, Verdict::Done].into_iter().find(|verdict| said.contains(verdict))
    }
}

impl Store {
    /// Answers the note that a step checks. One that's wrong for anybody is wrong. Gives how many fixes didn't do it before
    /// the one that this is about.
    pub(crate) fn answer_note_with_others(
        &self,
        plan: &ListedPlan,
        step: &Step,
        answer: Option<(Verdict, &str)>,
    ) -> Result<usize> {
        let (project, id) = (plan.project.as_str(), step.note.as_str());
        let Some(note) = self.note_of(project, id) else { return Ok(0) };
        if !plan.has_note_for_all(step) {
            return self.answer_note(project, id, answer).map(|()| 0);
        }
        match (plan.others_say(&step.key), answer) {
            (Some(Verdict::Wrong), Some((Verdict::Wrong, text))) if note.status == Status::Claude => {
                if !note.added.iter().any(|added| added.text == text.trim()) {
                    self.add(project, id, text, Local::now())?;
                }
            }
            (Some(Verdict::Wrong), _) => {}
            // It was only wrong for you.
            (Some(Verdict::Done), None | Some((Verdict::Skipped, _))) => {
                self.answer_note(project, id, Some((Verdict::Done, "")))?;
            }
            (_, answer) => self.answer_note(project, id, answer)?,
        }
        Ok(tries(&note))
    }
}

#[cfg(test)]
#[path = "plan_each_tests.rs"]
mod tests;
