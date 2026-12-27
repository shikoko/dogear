//! Changes single steps of a test plan, and leaves its other lines as they are. All the changes of a call go in, or none
//! do. A step that's changed is still the same one, so it keeps its answer.

use std::fs;

use chrono::Local;
use rmcp::schemars;
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::plan::{self, Step, plain};
use crate::plan_archive::plain_name;
use crate::plan_check::Mistake;
use crate::plan_draft::Draft;
use crate::plan_head::{About, BETWEEN};
use crate::plan_keys::{by_words, normal};
use crate::plan_named::{find, ids, named, one_step, place_for, section_for_text};
use crate::plan_ready::wrong_reason;
use crate::plan_ways;
use crate::plans::ListedPlan;
use crate::store::{Store, write_whole};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars", inline)]
pub enum Action {
    Replace,
    Add,
    Remove,
    Title,
    Text,
    Version,
    NotReady,
    Ready,
    Round,
    Replaced,
}

/// One change to a test plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars", inline)]
pub struct Change {
    pub action: Action,
    /// To replace or remove: the step's own `[id: …]`, or its words if it has none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// To replace or add: all of the step, with the lines under it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub step: String,
    /// To add: the id of the step that it comes after.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub after: String,
    /// To add at the end of a section, instead of `after`: the section's name. For `text`: the heading that it's under.
    /// Leave it out for the text under the plan's title.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub section: String,
    /// The plan's new title.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// All of the new text under the title or the heading, in plain sentences. It takes the place of the sentences there.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// The new version, for the plan's `Version:` line.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub version: String,
    /// Why the plan can't be tested yet, in a few words that the person understands.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reason: String,
    /// The name of the round of testing that the plan belongs to, the same in every plan of that round.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub round: String,
    /// The plan's place in its round, from 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<u32>,
    /// The names of the plans that replace this one, as `send_plan` gives them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by: Vec<String>,
}

/// What's wrong with a change, and in which line of its step, from 1. 0 if it's not about a line.
pub(crate) type Wrong = Vec<Mistake>;

pub(crate) fn wrong(words: impl Into<String>) -> Wrong {
    vec![Mistake { line: 0, words: words.into() }]
}

impl Store {
    /// Makes these changes to a plan, as it is at this moment. Gives the plan as it is after, and for each change the keys
    /// of the steps that it wrote. `check` also looks for mistakes that only the project's notes can show.
    pub fn change_plan(
        &self,
        project: &str,
        name: &str,
        changes: &[Change],
        check: bool,
    ) -> Result<(ListedPlan, Vec<Vec<String>>)> {
        let old = self.plan(project, name)?;
        // The plan still says which step an answer is for.
        self.settle(&old)?;
        let draft = {
            // It's written by way of a file with the same name as the answers', and nobody else changes it meanwhile.
            let _turn = self.turn_to_answer();
            let before = fs::read_to_string(&old.file)?;
            if check {
                let found = self.not_to_archive(&old, changes);
                if !found.is_empty() {
                    let found: Vec<_> = found.iter().map(|(at, words)| in_words(*at, &wrong(words)[0])).collect();
                    return Err(nothing_changed(&found));
                }
            }
            let draft = changed(&before, changes)?;
            let after = draft.text();
            if check {
                let had: Vec<_> = self.check_plan(project, &before).into_iter().map(|it| seen(&before, it)).collect();
                let touched = |step: &Step| draft.by(step.lines.start).is_some();
                let mut found = self.check_plan(project, &after);
                found.extend(plan_ways::strayed(&plan::read(&before), &draft.plan, touched));
                let new: Vec<_> = found.into_iter().filter_map(|it| new_mistake(&draft, &after, it, &had)).collect();
                if !new.is_empty() {
                    return Err(nothing_changed(&new));
                }
            }
            self.keep_earlier(project, name, &draft.plan, Local::now())?;
            write_whole(&old.file, after.as_bytes())?;
            draft
        };
        let written = |change: usize| {
            let own = |step: &&Step| draft.by(step.lines.start).is_some_and(|by| by.0 == change);
            draft.plan.steps().filter(own).map(|step| step.key.clone()).collect()
        };
        Ok((self.plan(project, name)?, (0..changes.len()).map(written).collect()))
    }
}

/// The plan with all the changes in it. Every change that can't be made is in the error, and not only the first.
fn changed(text: &str, changes: &[Change]) -> Result<Draft> {
    if changes.is_empty() {
        return Err(Error::said("There are no changes in `changes`."));
    }
    let mut draft = Draft::new(text);
    let mut found = Vec::new();
    for (at, change) in changes.iter().enumerate() {
        if let Err(wrong) = make(&mut draft, at, change) {
            found.extend(wrong.iter().map(|it| in_words(at, it)));
        }
    }
    if !found.is_empty() {
        let plan = plan::read(text);
        let is_lost = |named: &String| !named.is_empty() && find(&plan, named).is_none();
        if changes.iter().any(|change| is_lost(&change.id) || is_lost(&change.after)) {
            let last = found.len() - 1;
            found[last] += &format!("\n\nThe steps in the plan:\n{}", ids(&plan));
        }
        return Err(nothing_changed(&found));
    }
    draft.tidy();
    if draft.plan.steps().next().is_none() {
        return Err(Error::said("Nothing is changed, because there would be no steps left in the plan."));
    }
    Ok(draft)
}

fn nothing_changed(why: &[String]) -> Error {
    Error::said(format!("Nothing is changed. Put these right, and send all the changes again:\n- {}", why.join("\n- ")))
}

fn in_words(change: usize, wrong: &Mistake) -> String {
    let line = if wrong.line == 0 { String::new() } else { format!(", line {}", wrong.line) };
    format!("Change {}{line}: {}", change + 1, wrong.words)
}

/// A mistake with its line in words, as lines move.
fn seen(text: &str, mistake: Mistake) -> (String, String) {
    (text.lines().nth(mistake.line.saturating_sub(1)).unwrap_or_default().trim().to_string(), mistake.words)
}

/// A mistake in words, by the change that made it. None if the plan had it before.
fn new_mistake(draft: &Draft, text: &str, mistake: Mistake, had: &[(String, String)]) -> Option<String> {
    if let Some((change, line)) = draft.by(mistake.line.saturating_sub(1)) {
        return Some(in_words(change, &Mistake { line: line + 1, ..mistake }));
    }
    let new = seen(text, mistake);
    (!had.contains(&new)).then(|| format!("At \"{}\" in the plan: {}", new.0, new.1))
}

fn make(draft: &mut Draft, at: usize, change: &Change) -> std::result::Result<(), Wrong> {
    let fits = match change.action {
        Action::Replace => {
            let new = one_step(&change.step)?;
            let old = named(&draft.plan, &change.id, "id")?.clone();
            let id = old.id_to_keep();
            if !new.id.is_empty() && normal(&new.id) != normal(id) {
                return Err(wrong(format!(
                    "This step goes by \"{id}\". Leave its `[id: …]` out, or write that in it, and it keeps its answer. If \
                     it's another step, remove this one and add that."
                )));
            }
            // Without its id it would be another step, and without the other it wouldn't be to test again any more.
            let mut marks = String::new();
            if new.id.is_empty() && (!old.id.is_empty() || by_words(&new) != id) {
                marks += &format!(" [id: {id}]");
            }
            if new.again.is_empty() && !old.again.is_empty() {
                marks += &format!(" [again: {}]", old.again);
            }
            draft.put_step(at, old.lines.clone(), old.lines.start, (&change.step, &new), &marks)
        }
        Action::Add => {
            let new = one_step(&change.step)?;
            if new.id.is_empty() {
                return Err(wrong("End the new step with an `[id: …]` of its own, so that you can change it later."));
            }
            if find(&draft.plan, &new.id).is_some() {
                return Err(wrong(format!(
                    "The plan already has a step that goes by \"{}\". Replace that one, or give this one another id.",
                    new.id
                )));
            }
            let beside = place_for(&draft.plan, change)?;
            draft.put_step(at, beside.end..beside.end, beside.start, (&change.step, &new), "")
        }
        Action::Remove => {
            let step = named(&draft.plan, &change.id, "id")?.clone();
            draft.take_out(&step)
        }
        Action::Title => {
            let title = change.title.trim();
            if title.is_empty() || title.lines().count() > 1 {
                return Err(wrong("Write the plan's new title in `title`, on one line."));
            }
            draft.put_about(at, About::Title, title) && draft.plan.title == plain(title)
        }
        Action::Text => {
            if change.text.trim().is_empty() {
                return Err(wrong("Write the new text in `text`."));
            }
            let section = section_for_text(&draft.plan, &change.section)?;
            if !draft.put_text(at, section, &change.text) {
                return Err(wrong(
                    "Write `text` in plain sentences, without a list, a heading or a line like \"Branch:\", and end it with a \
                     full stop.",
                ));
            }
            true
        }
        Action::Version => {
            let version = change.version.trim();
            if version.is_empty() || version.contains(char::is_whitespace) {
                return Err(wrong("Write the app's new version in `version`, and nothing else."));
            }
            draft.put_about(at, About::Version, version)
        }
        Action::NotReady => {
            if let Some(words) = wrong_reason(&change.reason) {
                return Err(wrong(words));
            }
            draft.put_about(at, About::NotReady, change.reason.trim()) && !draft.plan.not_ready.is_empty()
        }
        Action::Ready => draft.take_about(About::NotReady),
        Action::Round => {
            let round = change.round.trim();
            if (round.is_empty() && change.order.is_none()) || round.lines().count() > 1 {
                return Err(wrong("Write the round's name in `round`, the plan's place in it in `order`, or both."));
            }
            let named = round.is_empty() || draft.put_about(at, About::Round, round);
            let order = change.order.map(|order| order.to_string());
            named && order.is_none_or(|order| draft.put_about(at, About::Order, &order))
        }
        Action::Replaced => {
            let by: Vec<_> = change.by.iter().map(|name| plain_name(name)).filter(|name| !name.is_empty()).collect();
            if by.is_empty() {
                return Err(wrong("Write the names of the plans that replace this one in `by`."));
            }
            draft.put_about(at, About::Newer, &by.join(BETWEEN))
        }
    };
    let words =
        "This plan is written in a way that Dogear can't change a step at a time. Send all of it with `send_plan`.";
    if fits { Ok(()) } else { Err(wrong(words)) }
}

#[cfg(test)]
#[path = "plan_change_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "plan_words_tests.rs"]
mod words_tests;
