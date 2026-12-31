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
use crate::plan_move::Moves;
use crate::plan_named::{find, ids, named, one_step, place_for, section_for_text};
use crate::plan_ready::wrong_reason;
use crate::plan_ways::{self, NOTHING_ASKS};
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
    Move,
    Replaced,
}

/// One change to a test plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars", inline)]
pub struct Change {
    pub action: Action,
    /// To replace, remove or move: the step's own `[id: …]`, or its words if it has none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// To replace or add: all of the step, with the lines under it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub step: String,
    /// To add or move: the id of the step that it comes after.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub after: String,
    /// To add or move to the end of a section, instead of `after`: the section's name. For `text`: the heading that it's under.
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
    /// To move: the name of the plan that the step goes to, as `send_plan` gives it. To split a long plan that they've
    /// started, send the new plans first, and then move the steps there. A step takes along their answer, its notes and how
    /// its commands went. It goes under the heading that it has here, unless you say `after` or `section`. If the other plan
    /// has a step with that id, only the answer goes there. Move a step with an `Ask:` together with the ones for its
    /// answers. Once every step has moved, this plan is in the archive.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub to: String,
    /// The names of the plans that replace this one, as `send_plan` gives them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by: Vec<String>,
}

impl Change {
    /// With nothing said for it yet.
    pub(crate) fn new(action: Action) -> Self {
        let none = String::new;
        let (id, step, after, section, title) = (none(), none(), none(), none(), none());
        let (text, version, reason, round, to) = (none(), none(), none(), none(), none());
        let (order, by) = (None, Vec::new());
        Self { action, id, step, after, section, title, text, version, reason, round, order, to, by }
    }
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
        self.settle_targets(&old, changes)?;
        let (draft, moves) = {
            // It's written by way of a file with the same name as the answers', and nobody else changes it meanwhile.
            let _turn = self.turn_to_answer();
            let before = fs::read_to_string(&old.file)?;
            let mut moves = Moves::new(self, &old, changes)?;
            let draft = changed(&before, changes, &mut moves)?;
            if check {
                let mut found = self.not_to_archive(&old, changes, &moves);
                found.extend(self.not_to_move(&moves));
                let mut found: Vec<_> = found.iter().map(|(at, words)| in_words(*at, &wrong(words)[0])).collect();
                found.extend(self.new_mistakes(project, &before, &draft, |_| true));
                for target in &moves.targets {
                    // Whatever else is wrong with a step that moved there was wrong before.
                    let new = self.new_mistakes(project, &target.before, &target.draft, |it| it.words == NOTHING_ASKS);
                    found.extend(new.into_iter().map(|words| format!("In `{}`: {words}", target.plan.name)));
                }
                if !found.is_empty() {
                    return Err(nothing_changed(&found));
                }
            }
            if moves.went_to().is_empty() {
                self.keep_earlier(project, name, &draft.plan, Local::now())?;
            } else {
                self.move_out(&moves)?;
                self.keep_earlier(project, name, &moves.with_these(&draft.plan), Local::now())?;
            }
            write_whole(&old.file, draft.text().as_bytes())?;
            (draft, moves)
        };
        self.notes_follow(&moves)?;
        let written = |change: usize| {
            let own = |step: &&Step| draft.by(step.lines.start).is_some_and(|by| by.0 == change);
            draft.plan.steps().filter(own).map(|step| step.key.clone()).collect()
        };
        Ok((self.plan(project, name)?, (0..changes.len()).map(written).collect()))
    }

    /// What's wrong in the plan now and wasn't before. `counts` says which mistakes in a changed step do.
    fn new_mistakes(
        &self,
        project: &str,
        before: &str,
        draft: &Draft,
        counts: impl Fn(&Mistake) -> bool,
    ) -> Vec<String> {
        let after = draft.text();
        let had: Vec<_> = self.check_plan(project, before).into_iter().map(|it| seen(before, it)).collect();
        let by = |line: usize| draft.by(line);
        let mut found = self.check_plan(project, &after);
        found.retain(|it| by(it.line.saturating_sub(1)).is_none() || counts(it));
        found.extend(plan_ways::strayed(&plan::read(before), &draft.plan, |step| by(step.lines.start).is_some()));
        found.into_iter().filter_map(|it| new_mistake(draft, &after, it, &had)).collect()
    }
}

/// The plan with all the changes in it. Every change that can't be made is in the error, and not only the first.
fn changed(text: &str, changes: &[Change], moves: &mut Moves) -> Result<Draft> {
    if changes.is_empty() {
        return Err(Error::said("There are no changes in `changes`."));
    }
    let mut draft = Draft::new(text);
    let mut found = Vec::new();
    for (at, change) in changes.iter().enumerate() {
        let made = match change.action {
            Action::Move => moves.make(&mut draft, at, change),
            _ => make(&mut draft, at, change),
        };
        if let Err(wrong) = made {
            found.extend(wrong.iter().map(|it| in_words(at, it)));
        }
    }
    if !found.is_empty() {
        let plan = plan::read(text);
        let is_lost = |named: &String| !named.is_empty() && find(&plan, named).is_none();
        let is_here = |change: &Change| change.action != Action::Move;
        if changes.iter().any(|change| is_lost(&change.id) || (is_here(change) && is_lost(&change.after))) {
            let last = found.len() - 1;
            found[last] += &format!("\n\nThe steps in the plan:\n{}", ids(&plan));
        }
        return Err(nothing_changed(&found));
    }
    draft.tidy();
    if draft.plan.steps().next().is_some() {
        return Ok(draft);
    }
    // All of it is in the other plans now, so they replace this one.
    let newer = moves.went_to().join(BETWEEN);
    if !newer.is_empty() && (!draft.plan.newer.is_empty() || draft.put_about(changes.len() - 1, About::Newer, &newer)) {
        return Ok(draft);
    }
    Err(Error::said("Nothing is changed, because there would be no steps left in the plan."))
}

fn nothing_changed(why: &[String]) -> Error {
    Error::said(format!("Nothing is changed. Put these right, and send all the changes again:\n- {}", why.join("\n- ")))
}

fn in_words(change: usize, wrong: &Mistake) -> String {
    let line = if wrong.line == 0 { String::new() } else { format!(", line {}", wrong.line) };
    format!("Change {}{line}: {}", change + 1, wrong.words)
}

/// A mistake with its line in words, as lines move.
pub(crate) fn seen(text: &str, mistake: Mistake) -> (String, String) {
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

pub(crate) fn make(draft: &mut Draft, at: usize, change: &Change) -> std::result::Result<(), Wrong> {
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
            if new.page.is_empty() && !old.page.is_empty() {
                marks += &format!(" [page: {}]", old.page);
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
        // It's in two plans (plan_move.rs).
        Action::Move => false,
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
