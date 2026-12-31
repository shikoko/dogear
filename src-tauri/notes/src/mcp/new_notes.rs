//! The notes that an AI hears of by itself, if it asked for that when it began to wait (waits.rs): new ones that nobody has
//! taken yet, and ones that came back because the fix didn't do it.

use std::collections::BTreeSet;
use std::fmt::Write;
use std::fs;

use chrono::{DateTime, Local, TimeDelta};

use super::pages::AT_ONCE;
use crate::note::Status;
use crate::plan::Step;
use crate::plans::ListedPlan;
use crate::store::{Listed, Store};

/// The person can be about to make another one, so a wait only ends when there hasn't been one for this long.
const QUIET: TimeDelta = TimeDelta::minutes(1);
/// They can go on and on, and the first one mustn't wait for ever.
const LONGEST: TimeDelta = TimeDelta::minutes(5);
/// How much of each note is given. `read_note` has all of it.
const START: usize = 1_200;

/// The notes that an AI was told of.
pub(super) type KnownNotes = BTreeSet<String>;

/// None if there's nothing to tell about it. It has another name each time it comes back.
fn as_known(listed: &Listed) -> Option<String> {
    let tries = listed.note.still_wrong.len();
    match listed.note.status {
        _ if !listed.unreadable.is_empty() => None,
        Status::New => Some(listed.id.clone()),
        Status::Claude if tries > 0 => Some(format!("{}/{tries}", listed.id)),
        _ => None,
    }
}

/// What an AI knows that waits in this project for the first time. New notes aren't in it, as nobody may have seen them.
pub(super) fn known_at_first(store: &Store, project: &str) -> KnownNotes {
    let came_back = |it: &Listed| it.project == project && it.note.status != Status::New;
    store.list().iter().filter(|it| came_back(it)).filter_map(as_known).collect()
}

/// The AI has read this note itself.
pub(super) fn has_read(known: &mut KnownNotes, listed: &Listed) -> bool {
    as_known(listed).is_some_and(|it| known.insert(it))
}

/// What there is to tell an AI about a project's notes.
pub(super) struct NewNotes {
    /// The oldest first.
    ready: Vec<Listed>,
    /// Others are on their way, or will soon be all there.
    is_saving: bool,
    is_due: bool,
    /// The names of all notes that there's something to tell about.
    all: KnownNotes,
}

impl NewNotes {
    pub fn of(store: &Store, project: &str, known: &KnownNotes, now: DateTime<Local>) -> Self {
        let notes = store.list().into_iter().rev().filter(|it| it.project == project);
        let named: Vec<_> = notes.filter_map(|it| Some((as_known(&it)?, it))).collect();
        let all = named.iter().map(|(name, _)| name.clone()).collect();
        let new = named.into_iter().filter(|(name, _)| !known.contains(name)).map(|(_, it)| it);
        let (saving, ready): (Vec<_>, Vec<_>) = new.partition(|it| it.note.is_saving(now));
        let written: Vec<_> = ready.iter().map(|it| written(it).unwrap_or(now)).collect();
        let is_since = |at: Option<&DateTime<Local>>, long: TimeDelta| at.is_some_and(|at| now - *at >= long);
        let is_quiet = saving.is_empty() && is_since(written.iter().max(), QUIET);
        let is_due = is_quiet || is_since(written.iter().min(), LONGEST);
        Self { ready, is_saving: !saving.is_empty(), is_due, all }
    }

    pub fn is_empty(&self) -> bool {
        self.ready.is_empty()
    }

    /// The person hasn't made another one for a while, so it's time to tell.
    pub fn is_due(&self) -> bool {
        self.is_due
    }

    /// It will be time to tell without anything else happening.
    pub fn is_coming(&self) -> bool {
        self.is_saving || !self.ready.is_empty()
    }

    /// The AI is told all of `ready` now. What's still being saved is for the next time.
    pub fn tell(&self, known: &mut KnownNotes) {
        // One that was taken or deleted doesn't have to be remembered.
        known.retain(|name| self.all.contains(name));
        known.extend(self.ready.iter().filter_map(as_known));
    }

    pub fn in_words(&self, store: &Store, now: DateTime<Local>) -> String {
        let mut plans = store.plans();
        plans.sort_by_key(|plan| plan.archived);
        let mut words = match self.ready.len() {
            1 => "They made a note:\n".into(),
            count => format!("They made {count} notes:\n"),
        };
        for listed in self.ready.iter().take(AT_ONCE) {
            let (note, said) = (&listed.note, listed.note.still_wrong.last().map_or(&listed.note.text, |it| &it.text));
            let _ = write!(words, "\n- `{}/{}`", listed.project, listed.id);
            if note.status == Status::Claude {
                words += ", which came back: it's still wrong";
            }
            words += &place(&plans, listed);
            if !note.page.is_empty() {
                let _ = write!(words, ", on the wiki's page `{}`", note.page);
            }
            let by = note.still_wrong.last().map_or(note.by, |it| it.by);
            if let Some(name) = store.who(&listed.project).other(by) {
                let _ = write!(words, ", from {name}");
            }
            for line in start(said).lines() {
                let _ = write!(words, "\n  > {line}");
            }
            if note.saving || note.is_saving(now) {
                words += "\n  Its picture or its video isn't there.";
            }
        }
        if self.ready.len() > AT_ONCE {
            let _ = write!(words, "\n\n{} more: `list_notes` has them.", self.ready.len() - AT_ONCE);
        }
        words + "\n\n"
    }
}

/// When it was last written: here, or in the cloud copy, when it came there.
fn written(listed: &Listed) -> Option<DateTime<Local>> {
    let file = fs::metadata(listed.folder.join("note.json")).ok()?;
    Some(file.modified().ok()?.into())
}

fn start(text: &str) -> String {
    if text.chars().count() <= START {
        return text.trim().into();
    }
    text.chars().take(START).chain(['…']).collect()
}

/// Which film it's about, or where in a test plan they were: at the step they made it at, or at the one that checks it.
fn place(plans: &[ListedPlan], listed: &Listed) -> String {
    let (note, id) = (&listed.note, listed.id.as_str());
    if let Some(moment) = &note.film {
        return format!(", on {}", moment.in_words());
    }
    let mut its = plans.iter().filter(|plan| plan.project == listed.project);
    let found: Option<(&ListedPlan, Option<&Step>)> = if note.status == Status::Claude {
        its.find_map(|plan| Some((plan, Some(plan.plan.steps().find(|step| step.note == id)?))))
    } else {
        its.find(|plan| plan.name == note.plan).map(|plan| (plan, plan.step(&note.step)))
    };
    let Some((plan, step)) = found else { return String::new() };
    let is_aside = step.is_none() && note.step.is_empty();
    let step = step.map(|step| format!("at \"{}\" ", step.in_words(", "))).unwrap_or_default();
    let title = if plan.plan.title.is_empty() { String::new() } else { format!(" (\"{}\")", plan.plan.title) };
    let aside = if is_aside { ", but not about one of its steps" } else { "" };
    format!(", {step}in the test plan `{}`{title}{aside}", plan.name)
}
