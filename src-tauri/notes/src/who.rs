//! Who is on which test plan of a shared project, so that nobody tests the same one twice. Only the server can say who was
//! first. What it says is written down here (src/plan_lock.rs), so that everything that reads the plans knows it too.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::plans::ListedPlan;
use crate::store::{Store, is_plain, write_whole};

/// Has what this PC knows of its shared projects. The dot keeps it from being taken for a project.
const FOLDER: &str = ".shared";
const FILE: &str = "who.json";
/// The one who shares a project.
pub const OWNER: u32 = 1;

/// A person who is on a test plan. The times are in milliseconds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lock {
    pub plan: String,
    pub person: u32,
    pub since: i64,
    pub last: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Who {
    /// Your number. 0 for a project that isn't shared.
    pub me: u32,
    /// What everyone is called, by their number.
    pub names: BTreeMap<u32, String>,
    /// Who is in it now. Somebody who left is still called what they were.
    pub members: Vec<u32>,
    pub locks: Vec<Lock>,
    /// The numbers of whoever does git.
    pub git: Vec<u32>,
    /// The plans that somebody took over from you, until you've started another.
    pub lost: Vec<String>,
}

/// Somebody else in the project, as the windows show them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Somebody {
    pub number: u32,
    pub name: String,
}

/// Who is on a plan, as the windows show it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Held {
    pub number: u32,
    pub name: String,
    /// It's you.
    pub mine: bool,
    pub since: i64,
    pub last: i64,
    /// They took it over from you.
    pub lost: bool,
}

/// The folder with what this PC knows of a shared project.
pub fn folder_of(root: &Path, project: &str) -> PathBuf {
    root.join(FOLDER).join(project)
}

/// What's known about the project of the note in this folder, for whoever has nothing else.
pub(crate) fn who_around(note: &Path) -> Who {
    let known = note.parent().and_then(|project| Some((project.parent()?, project.file_name()?.to_str()?)));
    known.map(|(root, project)| read(root, project)).unwrap_or_default()
}

fn read(root: &Path, project: &str) -> Who {
    let text = fs::read_to_string(folder_of(root, project).join(FILE)).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

/// What has nobody's number is from before others came, so it's from the one who shares the project.
pub(crate) fn known(by: u32) -> u32 {
    if by == 0 { OWNER } else { by }
}

impl Who {
    pub fn is_shared(&self) -> bool {
        self.me != 0
    }

    /// Whoever does git, if that isn't you.
    pub(crate) fn for_git(&self) -> Vec<Somebody> {
        self.for_git_of(self.me)
    }

    /// The same, for somebody else.
    pub(crate) fn for_git_of(&self, person: u32) -> Vec<Somebody> {
        let is_yours = !self.is_shared() || self.git.contains(&person);
        self.called(self.git.iter().filter(|_| !is_yours))
    }

    /// Everyone who's in the project now, also you. Nobody while it isn't shared.
    pub(crate) fn members(&self) -> Vec<Somebody> {
        if self.members.is_empty() { self.called(self.names.keys()) } else { self.called(self.members.iter()) }
    }

    fn called<'a>(&self, people: impl Iterator<Item = &'a u32>) -> Vec<Somebody> {
        people.filter_map(|&number| Some(Somebody { number, name: self.name(number)?.to_string() })).collect()
    }

    fn is_mine(&self, plan: &str) -> bool {
        self.locks.iter().any(|lock| lock.plan == plan && lock.person == self.me)
    }

    /// What someone is called, also if it's you. None while nobody else is there.
    pub(crate) fn name(&self, by: u32) -> Option<&str> {
        (self.is_shared() && self.names.len() > 1)
            .then(|| self.names.get(&known(by)).map_or("Somebody else", String::as_str))
    }

    /// What to call whoever said something, unless that's you.
    pub(crate) fn other(&self, by: u32) -> Option<&str> {
        self.name(by).filter(|_| known(by) != self.me)
    }

    pub(crate) fn on(&self, plan: &str) -> Option<Held> {
        let lock = self.locks.iter().find(|lock| lock.plan == plan)?;
        Some(Held {
            number: lock.person,
            name: self.names.get(&lock.person).cloned().unwrap_or_default(),
            mine: lock.person == self.me,
            since: lock.since,
            last: lock.last,
            lost: self.lost.iter().any(|lost| lost == plan),
        })
    }
}

/// What you say about a note is the answer to the step that checks it, too. So it waits for whoever is on that plan.
pub fn note_not_taken(store: &Store, project: &str, note: &str) -> Result<()> {
    if !store.who(project).is_shared() {
        return Ok(());
    }
    let plans = store.plans();
    let checks = |plan: &&ListedPlan| plan.project == project && plan.plan.steps().any(|step| step.note == note);
    match plans.iter().filter(checks).find(|plan| plan.is_taken()) {
        Some(ListedPlan { held: Some(Held { name, .. }), plan, .. }) => {
            Err(Error::said(format!("{name} is testing this, in \"{}\".", plan.title)))
        }
        _ => Ok(()),
    }
}

impl ListedPlan {
    pub fn is_mine(&self) -> bool {
        self.held.as_ref().is_some_and(|held| held.mine)
    }

    /// Somebody else has it, whether or not anything is left to do in it.
    fn is_theirs(&self) -> bool {
        self.held.as_ref().is_some_and(|held| !held.mine)
    }

    /// Somebody else is on it, so you can read it and not answer it.
    pub fn is_taken(&self) -> bool {
        self.is_theirs() && !self.archived && !self.is_done()
    }

    /// There's something to do or to tell in it, and nobody else has it.
    pub(crate) fn is_free(&self) -> bool {
        self.is_live() && !self.is_theirs()
    }
}

impl Store {
    pub fn who(&self, project: &str) -> Who {
        if is_plain(project) { read(self.root(), project) } else { Who::default() }
    }

    /// Writes down who is on which plan, and finds out what was taken over from you. True if any of it is news.
    pub fn keep_who(&self, project: &str, mut who: Who) -> Result<bool> {
        let before = self.who(project);
        let has_begun = who.locks.iter().any(|lock| lock.person == who.me && !before.is_mine(&lock.plan));
        let theirs = who.locks.iter().filter(|lock| lock.person != who.me).map(|lock| &lock.plan);
        let is_lost = |plan: &&String| before.is_mine(plan) || (before.lost.contains(plan) && !has_begun);
        who.lost = theirs.filter(is_lost).cloned().collect();
        if who == before {
            return Ok(false);
        }
        self.write_who(project, &who).map(|()| true)
    }

    /// You know what was taken over from you.
    pub fn lost_seen(&self, project: &str) -> Result<()> {
        let mut who = self.who(project);
        if std::mem::take(&mut who.lost).is_empty() { Ok(()) } else { self.write_who(project, &who) }
    }

    fn write_who(&self, project: &str, who: &Who) -> Result<()> {
        let folder = folder_of(self.root(), project);
        fs::create_dir_all(&folder)?;
        write_whole(&folder.join(FILE), &serde_json::to_vec(who)?)
    }
}

#[cfg(test)]
#[path = "who_tests.rs"]
mod tests;
