//! Follows the shared projects of one cloud copy: first what's new there is done here, and then what's different here is
//! sent there. The server refuses a change by a PC that hasn't seen the last one, and then it starts over.

use std::collections::BTreeMap;
use std::path::Path;

use dogear_notes::store::Store;
use dogear_notes::who::Lock;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::asks::{Invited, Member, Person, Project};
use super::outbox::Outbox;
use super::seen::Seen;
use super::send::Went;
use crate::server::Server;
use crate::version::version;
use crate::{Problem, Result};

/// Others can be busy there while Dogear sends. The rest is for the next round.
const TRIES: usize = 5;

/// A shared project: its folder here, and what it's called where it's shared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shares {
    pub here: String,
    pub there: String,
}

/// How a shared project is, and who's in it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OfProject {
    pub name: String,
    pub members: Vec<Member>,
    pub locks: Vec<Lock>,
    /// Only for whoever shares it.
    pub invited: Vec<Invited>,
    /// Plans with answers here that wait, as somebody else is on them.
    pub locked: Vec<String>,
    /// Notes that don't fit.
    pub waiting: usize,
    /// Something here that the cloud copy didn't take. The rest did go.
    pub problem: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Now {
    pub me: u32,
    pub people: Vec<Person>,
    pub used: u64,
    pub most: u64,
    /// By the folder here. None for one that this person isn't in any more. One that it didn't come to isn't there.
    pub projects: BTreeMap<String, Option<OfProject>>,
}

pub struct Following {
    pub server: Server,
    outbox: Outbox,
    /// What the server knows of this PC, by the project.
    told: BTreeMap<String, Value>,
    version: String,
}

/// One project in one round.
pub(super) struct One<'a> {
    pub server: &'a Server,
    pub store: &'a Store,
    pub project: &'a Shares,
    pub outbox: &'a mut Outbox,
    pub seen: &'a mut Seen,
    /// How much room there is.
    pub free: u64,
    pub version: &'a str,
}

impl Following {
    pub fn new(server: Server) -> Self {
        Self { server, outbox: Outbox::default(), told: BTreeMap::new(), version: version() }
    }

    /// `pcs` has what this PC has of each project, by its folder here. `left` hears how many notes are still to come or
    /// to be sent, whenever that changes, and gives false to stop there.
    pub fn round(
        &mut self,
        store: &Store,
        projects: &[Shares],
        pcs: &BTreeMap<String, Value>,
        left: &mut dyn FnMut(usize) -> bool,
    ) -> Result<Now> {
        let open = |project: &Shares| Seen::open(store.root(), &project.here, &self.version);
        let mut seen: Vec<_> = projects.iter().map(open).collect();
        let mut tries = 0;
        let now = loop {
            let since = projects.iter().zip(&seen).map(|(it, seen)| (it.there.as_str(), seen.number)).collect();
            let news = pcs.iter().filter_map(|(here, pc)| Some((projects.iter().find(|it| it.here == *here)?, pc)));
            let pc = news.filter(|(it, pc)| self.told.get(&it.there) != Some(pc));
            let pc = pc.map(|(it, pc)| (it.there.as_str(), pc)).collect();
            let mut news = self.server.shared_news(&since, &pc)?;
            self.told.extend(pc.into_iter().map(|(there, pc)| (there.to_string(), pc.clone())));
            let mut now = Now { me: news.me, people: news.people, used: news.used, most: news.most, ..Now::default() };
            let (mut more, mut behind) = (false, false);
            for (project, seen) in projects.iter().zip(&mut seen) {
                let there = news.projects.remove(&project.there).flatten();
                let mut one = One {
                    server: &self.server,
                    store,
                    project,
                    outbox: &mut self.outbox,
                    seen,
                    free: now.most.saturating_sub(now.used),
                    version: &self.version,
                };
                let Some(there) = there else {
                    now.projects.insert(project.here.clone(), None);
                    continue;
                };
                let is_all = !there.more;
                let (of, went) = one.follow(there, news.me, left)?;
                now.projects.insert(project.here.clone(), Some(of));
                more |= !is_all;
                behind |= went == Went::Behind;
                if went == Went::Stopped {
                    left(0);
                    return Ok(now);
                }
            }
            tries += usize::from(behind);
            if (!more && !behind) || tries == TRIES {
                break now;
            }
        };
        left(0);
        Ok(now)
    }

    /// The project isn't shared any more, or this person isn't in it. Its notes and plans stay here as they are.
    pub fn forget(root: &Path, project: &str) -> Result<()> {
        Seen::forget(root, project)
    }
}

impl One<'_> {
    fn follow(&mut self, there: Project, me: u32, left: &mut dyn FnMut(usize) -> bool) -> Result<(OfProject, Went)> {
        let Project { name, members, locks, invited, changed, more } = there;
        let mut of = OfProject { name, members, locks, invited, ..OfProject::default() };
        let went = self.take(changed, left).and_then(|all| match (all, more) {
            (false, _) => Ok(Went::Stopped),
            // What's here can only be compared with all of what's there.
            (true, true) => Ok(Went::All),
            (true, false) => self.send(&mut of, me, left),
        });
        // Whatever went wrong, what's done is done.
        let saved = self.seen.save();
        let went = went?;
        saved?;
        Ok((of, went))
    }

    /// The path in the project's folder.
    pub fn path_here<'p>(&self, path: &'p str) -> Option<&'p str> {
        path.strip_prefix(self.project.there.as_str())?.strip_prefix('/')
    }

    pub fn path_there(&self, path: &str) -> String {
        format!("{}/{path}", self.project.there)
    }

    /// Only something that's wrong with what was asked is left out, and the rest goes on.
    pub fn unless_said<T>(&self, result: Result<T>, of: &mut OfProject) -> Result<Option<T>> {
        match result {
            Err(Problem::Said(words)) => {
                of.problem = words;
                Ok(None)
            }
            other => other.map(Some),
        }
    }
}
