//! What's on this computer for each project, so that an AI needn't ask the person: how git is in the project's folder
//! (git.rs), and which version of the app ran last. `mcp/pc.rs` says it in words. While Dogear is open it keeps this in
//! `.pc.json`, beside the projects' folders, and the cloud copy gets each project's part.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use chrono::{DateTime, FixedOffset, TimeDelta};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::Result;
use crate::note::{version_of, words};
use crate::store::write_whole;

/// While Dogear is open, everything here is at most this old.
pub const EVERY: TimeDelta = TimeDelta::minutes(5);
/// What a project's part is called in the cloud copy, in the project's folder.
pub const THERE: &str = "pc.json";
const FILE: &str = ".pc.json";

/// For one project.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct OnPc {
    /// When git was read. None if it never was.
    pub at: Option<DateTime<FixedOffset>>,
    /// Where the project's code is. Empty if nobody said.
    pub folder: String,
    pub git: Option<Git>,
    /// Why git couldn't be read.
    pub problem: String,
    pub ran: Option<Ran>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Git {
    /// Empty if it's on none.
    pub branch: String,
    /// The whole hash. Empty if there's no commit yet.
    pub commit: String,
    /// The branch on the remote that it follows, like `origin/main`. Empty if there's none.
    pub upstream: String,
    /// In commits. None if there's nothing to compare with.
    pub ahead: Option<u32>,
    pub behind: Option<u32>,
    pub fetched: Option<DateTime<FixedOffset>>,
    /// How many files aren't committed, and the names of the first ones, each with what became of it.
    pub uncommitted: usize,
    pub files: Vec<String>,
}

/// What a project's folder is at now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CheckedOut {
    /// Empty if it's on none.
    pub branch: String,
    /// The whole hash. Empty if there's no commit yet.
    pub commit: String,
}

/// The app, the last time it ran while Dogear was open.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Ran {
    /// These three are in the app's own words. Empty if it doesn't say.
    pub version: String,
    pub commit: String,
    pub built_at: String,
    /// The folder that it says it's made in.
    pub folder: String,
    /// When it was last seen running.
    pub at: DateTime<FixedOffset>,
}

impl Ran {
    /// What the app says about itself in its live file now.
    pub fn now(said: &Map<String, Value>, at: DateTime<FixedOffset>) -> Self {
        let its = |name| words(said.get(name));
        Self { version: version_of(said), commit: its("commit"), built_at: its("builtAt"), folder: its("folder"), at }
    }
}

pub type All = BTreeMap<String, OnPc>;

/// By the project's folder. Nothing, if the file can't be read: it's written again soon.
pub fn all(root: &Path) -> All {
    let text = fs::read_to_string(root.join(FILE)).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

pub fn save(root: &Path, all: &All) -> Result<()> {
    write_whole(&root.join(FILE), &serde_json::to_vec_pretty(all)?)
}

impl OnPc {
    /// The folder you chose for the project's commands, or else the one the app says.
    pub fn place(&self, chosen: Option<&String>) -> String {
        let said = || self.ran.as_ref().map(|ran| ran.folder.clone()).unwrap_or_default();
        chosen.filter(|folder| !folder.is_empty()).cloned().unwrap_or_else(said)
    }

    /// Asks git now.
    #[cfg(not(target_family = "wasm"))]
    pub fn read(&mut self, folder: String) {
        self.at = Some(chrono::Local::now().fixed_offset());
        (self.git, self.problem) = if folder.is_empty() {
            (None, String::new())
        } else {
            match crate::git::read(Path::new(&folder)) {
                Ok(git) => (Some(git), String::new()),
                Err(problem) => (None, problem.to_string()),
            }
        };
        self.folder = folder;
    }
}
