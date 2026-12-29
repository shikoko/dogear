//! What Dogear asks the server about a shared project (cloud/src/asks.ts, at /shared).

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Result;
use crate::server::{Room, Server};

/// Someone who shares a project. `number` stays the same whatever they're called, and gives them their colour.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Person {
    pub number: u32,
    pub name: String,
    /// What they were called before.
    pub was: Vec<String>,
}

/// Someone who's in a project.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Member {
    pub person: u32,
    /// Makes the commits, tags and pushes.
    pub git: bool,
    /// When their Dogear was there last, in milliseconds.
    pub last: i64,
    /// What their PC has of the project (on_pc.rs), as their Dogear says it.
    pub pc: Value,
}

/// Who is on a test plan. The times are in milliseconds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lock {
    pub plan: String,
    pub person: u32,
    pub since: i64,
    pub last: i64,
}

/// An invitation that nobody has used yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invited {
    pub id: u32,
    pub until: i64,
}

/// A new one. Only this once is its code known.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invitation {
    pub code: String,
    #[serde(flatten)]
    pub invited: Invited,
}

/// What an invitation is for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct About {
    /// Who shares the project.
    pub by: String,
    pub project: String,
    pub name: String,
    pub plans: usize,
    pub notes: usize,
    pub films: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Joined {
    pub me: u32,
    pub project: String,
}

/// One file that's different there, or gone if it has neither words nor a size.
#[derive(Clone, Debug, Deserialize)]
pub(super) struct Changed {
    pub path: String,
    pub number: u64,
    pub text: Option<String>,
    pub size: Option<u64>,
    /// When the words were changed, in milliseconds.
    pub at: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Project {
    pub name: String,
    pub members: Vec<Member>,
    pub locks: Vec<Lock>,
    #[serde(default)]
    pub invited: Vec<Invited>,
    pub changed: Vec<Changed>,
    pub more: bool,
}

#[derive(Debug, Deserialize)]
pub(super) struct News {
    pub me: u32,
    pub people: Vec<Person>,
    /// None for one that this person isn't in any more.
    pub projects: BTreeMap<String, Option<Project>>,
    pub used: u64,
    pub most: u64,
}

/// A change of one file, and the number that it had when it was last seen.
#[derive(Clone, Debug, Default, Serialize)]
pub(super) struct Edit {
    pub path: String,
    pub was: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Answered {
    /// The number that each file has now.
    Numbers(BTreeMap<String, u64>),
    /// Somebody changed these since, so nothing was changed.
    Behind(#[expect(dead_code, reason = "it looks at everything again")] Vec<String>),
    /// Somebody else is on the plan that these answers are for, so nothing was changed.
    Locked(Lock),
}

/// The server says that it did it, and nothing more.
#[derive(Deserialize)]
struct Done {}

impl Server {
    fn done(&self, what: &str, with: &Value) -> Result<()> {
        self.ask_at::<Done>(&format!("shared/{what}"), with).map(|Done {}| ())
    }

    /// Shares a project of your own, or calls it something else. `called` is your own name. False if an AI did something in
    /// it that has to be done here first.
    pub fn share(&self, project: &str, name: &str, called: &str) -> Result<bool> {
        #[derive(Deserialize)]
        struct Shared {
            #[serde(default)]
            done: bool,
        }
        let with = json!({ "project": project, "name": name, "as": called });
        self.ask_at::<Shared>("shared/share", &with).map(|Shared { done }| done)
    }

    /// Nobody else is in it any more, and it's only yours.
    pub fn unshare(&self, project: &str) -> Result<()> {
        self.done("unshare", &json!({ "project": project }))
    }

    pub fn invite(&self, project: &str) -> Result<Invitation> {
        self.ask_at("shared/invite", &json!({ "project": project }))
    }

    pub fn take_back(&self, project: &str, invited: u32) -> Result<()> {
        self.done("take-back", &json!({ "project": project, "id": invited }))
    }

    pub fn remove(&self, project: &str, person: u32) -> Result<()> {
        self.done("remove", &json!({ "project": project, "person": person }))
    }

    pub fn does_git(&self, project: &str, person: u32, does: bool) -> Result<()> {
        self.done("git", &json!({ "project": project, "person": person, "does": does }))
    }

    /// What an invitation is for, before you take it.
    pub fn about(&self, code: &str) -> Result<About> {
        self.ask_at("shared/invitation", &json!({ "code": code }))
    }

    /// A picture of the project, for the page of the invitation. False if there's none.
    pub fn picture(&self, code: &str, to: &Path) -> Result<bool> {
        let link: Option<String> = self.ask_at("shared/picture", &json!({ "code": code }))?;
        link.map_or(Ok(false), |link| self.download(&link, to))
    }

    /// If the answer gets lost, it can be asked again with the same secret.
    pub fn join(&self, code: &str, called: &str) -> Result<Joined> {
        self.ask_at("shared/join", &json!({ "code": code, "name": called }))
    }

    pub fn leave(&self, project: &str) -> Result<()> {
        self.done("leave", &json!({ "project": project }))
    }

    pub fn call_me(&self, name: &str) -> Result<()> {
        self.done("name", &json!({ "name": name }))
    }

    /// Starts a test plan, and says who is on it after this. `from` is the person you take it over from.
    pub fn start(&self, project: &str, plan: &str, from: Option<u32>) -> Result<Lock> {
        let mut with = json!({ "project": project, "plan": plan });
        if let Some(from) = from {
            with["from"] = from.into();
        }
        self.ask_at("shared/start", &with)
    }

    /// You've finished a plan, or hand it back.
    pub fn hand_back(&self, project: &str, plan: &str) -> Result<()> {
        self.done("back", &json!({ "project": project, "plan": plan }))
    }

    /// `since` has the last number that's done here, for each project. `pc` only what's different since it was told.
    pub(super) fn shared_news(&self, since: &BTreeMap<&str, u64>, pc: &BTreeMap<&str, &Value>) -> Result<News> {
        self.ask_at("shared/news", &json!({ "since": since, "pc": pc }))
    }

    pub(super) fn shared_room(&self, project: &str, sizes: &[u64]) -> Result<Option<Vec<Room>>> {
        self.ask_at("shared/room", &json!({ "project": project, "sizes": sizes }))
    }

    /// None for a file that's gone.
    pub(super) fn links(&self, project: &str, paths: &[String]) -> Result<Vec<Option<String>>> {
        self.ask_at("shared/links", &json!({ "project": project, "paths": paths }))
    }

    pub(super) fn change_shared(&self, project: &str, set: &[Edit], gone: &[Edit]) -> Result<Answered> {
        self.ask_at("shared/change", &json!({ "project": project, "set": set, "gone": gone }))
    }
}
