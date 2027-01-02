//! One step of a test plan, for your agent when you ask it about that step: what it says, and how it went. Reading it changes
//! nothing, as you can be in the middle of the plan.

use std::fs;

use crate::error::{Error, Result};
use crate::plan::Step;
use crate::plan_answers::{Answer, Verdict};
use crate::plan_each_words;
use crate::plan_named::{find, ids};
use crate::plan_result_notes::{aside, notes_of};
use crate::plan_results::{START_WITH, indented, step_in_words, title_of, what_of};
use crate::plans::ListedPlan;
use crate::store::{Listed, Store};

impl Store {
    /// The step that goes by `named`: its id, its words, or the key that the app copies.
    pub(crate) fn one_step(&self, plan: &ListedPlan, named: &str) -> Result<String> {
        if !plan.unreadable.is_empty() {
            return Err(Error::said(plan.unreadable.clone()));
        }
        let named = named.trim();
        let step = plan.step(named).or_else(|| find(&plan.plan, named)).ok_or_else(|| {
            let (name, ids) = (&plan.name, ids(&plan.plan));
            Error::said(format!("`{name}` has no step that goes by \"{named}\". The ids of its steps:\n\n{ids}"))
        })?;
        let text = fs::read_to_string(&plan.file)?;
        let lines: Vec<_> = text.lines().skip(step.lines.start).take(step.lines.len()).collect();
        let notes: Vec<_> = self.list().into_iter().filter(|note| note.project == plan.project).collect();
        let (who, runs) = (self.who(&plan.project), self.did_in_words(plan));

        let each: Vec<_> = plan.for_each_note(step).collect();
        let is_there = |it: &&Listed| it.note.plan == plan.name && each.iter().any(|step| step.is(&it.note.step));
        let made: Vec<&Listed> = notes.iter().filter(is_there).collect();
        let mut words =
            format!("{}\n\n{}\n\nHow it went, in the person's words:\n", place(plan, step), lines.join("\n"));
        let mut said = Vec::new();
        for step in &each {
            let (what, answer) = (what_of(step), plan.answers.get(&step.key));
            words += &format!(
                "\n- {}",
                match plan.each {
                    Some(_) => plan_each_words::at(plan, step, &what, &notes, &made),
                    None => step_in_words(step, &what, answer, &notes, &made, &who),
                }
            );
            if let Some(how) = runs.get(&step.key) {
                words += &format!("\n  {}", indented(how));
            }
            if let Some(last) = plan.before.get(&step.key) {
                words += &format!("\n  {}", last_time(last));
            }
            let theirs = plan.others().iter().filter_map(|other| other.answers.get(&step.key));
            let wrong = answer.into_iter().chain(theirs).filter(|answer| answer.verdict == Verdict::Wrong);
            said.extend(wrong.flat_map(|answer| notes_of(step, answer, &notes, &made)).map(|it| it.id.as_str()));
        }
        let others = made.iter().filter(|it| it.unreadable.is_empty() && !said.contains(&it.id.as_str()));
        let others: Vec<_> = others.map(|it| aside(plan, it, "", &who)).collect();
        if !others.is_empty() {
            words += &format!("\n\nNotes from this step that don't say that it's wrong:\n{}", others.join("\n"));
        }
        if let Some(at) = plan.run.iter().flat_map(|run| &run.steps).position(|ran| ran.step == each[0].key) {
            words += &format!("\n\nDogear also did it by itself, and filmed it: `read_run` with `step` {}.", at + 1);
        }
        if !made.is_empty() || !said.is_empty() {
            words += &format!("\n\n{START_WITH}");
        }
        Ok(words + "\n")
    }
}

/// Which plan it's in, and where.
fn place(plan: &ListedPlan, step: &Step) -> String {
    let mut words = format!("This step is in the test plan \"{}\" (`{}`)", title_of(plan), plan.name);
    if !plan.plan.version.is_empty() {
        words += &format!(" for {}", plan.plan.version);
    }
    let section = plan.plan.sections.iter().find(|section| section.steps.iter().any(|it| it.key == step.key));
    if let Some(section) = section.filter(|section| !section.name.is_empty()) {
        words += &format!(", under \"{}\"", section.name);
        if section.is_of_a_case() {
            words += &format!(" (test case `{}`)", section.case);
        }
    }
    words + ":"
}

/// What they said before it had to be tested again.
fn last_time(last: &Answer) -> String {
    let version = if last.version.is_empty() { String::new() } else { format!(", in {}", last.version) };
    let how = match last.verdict {
        Verdict::Done => "done",
        Verdict::Wrong => "wrong",
        Verdict::Skipped => "skipped",
    };
    let text = if last.text.is_empty() { String::new() } else { format!(". \"{}\"", indented(&last.text)) };
    format!("Last time{version}: {how}{text}")
}
