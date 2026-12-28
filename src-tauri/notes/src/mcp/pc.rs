//! Says how a project is on the person's computer (on_pc.rs), so that an AI needn't ask them whether they pulled or built.

use std::fmt::Write;

use chrono::{DateTime, FixedOffset, TimeDelta, Utc};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::service::RequestContext;
use rmcp::{RoleServer, tool, tool_router};

use super::inputs::ReadPc;
use super::pages::start;
use super::{Server, in_words, testing};
use crate::error;
use crate::on_pc::{EVERY, Git, OnPc, Ran};

/// Dogear sends what it read within half a minute, and a slow connection can take longer.
const LATE: TimeDelta = TimeDelta::minutes(2);

#[tool_router(router = pc_tools, vis = "pub(super)")]
impl Server {
    /// Shows how a project in Dogear is on the person's computer, so look here instead of asking them whether they pulled,
    /// built or committed: the branch and the commit in the project's folder, how far that's ahead of or behind its remote
    /// as of their last fetch, the names of the files that aren't committed, and the version of the app that ran last, with
    /// when.
    ///
    /// It only reads, and nothing here can pull, fetch, commit or change anything: the person does all of that themselves.
    /// It has the files' names and never what's in them. It starts with when it was read: if that's a while ago, their
    /// computer has been off or Dogear closed since, and it can be different now.
    #[tool(annotations(title = "See what's on the person's computer", read_only_hint = true, open_world_hint = false))]
    fn read_pc(
        &self,
        Parameters(asked): Parameters<ReadPc>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(self.pc(&asked.project))
    }
}

impl Server {
    fn pc(&self, named: &str) -> error::Result<String> {
        let project = testing::known(&self.store, named)?;
        Ok(match self.on_pc(&project) {
            Some(pc) => words(&project, &pc, Utc::now().fixed_offset()),
            None => format!(
                "Dogear on the person's computer hasn't sent anything about {project}'s folder yet. It does that by itself \
                 within a few minutes, while it's open. If it's an older Dogear, it needs an update first."
            ),
        })
    }

    /// None if it isn't in the cloud copy yet.
    fn on_pc(&self, project: &str) -> Option<OnPc> {
        #[cfg(not(target_family = "wasm"))]
        if self.cloud.is_none() {
            let root = self.store.root();
            let mut pc = crate::on_pc::all(root).remove(project).unwrap_or_default();
            let chosen = crate::settings::look(root).folders.remove(project);
            let folder = pc.place(chosen.as_ref());
            pc.read(folder);
            return Some(pc);
        }
        let text = std::fs::read_to_string(self.store.root().join(project).join(crate::on_pc::THERE)).ok()?;
        serde_json::from_str(&text).ok()
    }
}

fn words(project: &str, pc: &OnPc, now: DateTime<FixedOffset>) -> String {
    let mut words = format!("{project} on the person's computer");
    if let Some(at) = pc.at {
        let _ = write!(words, ", read {}", when(at, now));
        if now - at > EVERY + LATE {
            let _ = write!(
                words,
                ". While Dogear is open there, it reads this at least every {} minutes. So since then the computer has been off, \
                 or Dogear closed or without a connection, and this can be different now",
                EVERY.num_minutes()
            );
        }
    }
    words += ".\n";
    if !pc.folder.is_empty() {
        let _ = write!(words, "\n- Folder: `{}`", pc.folder);
    }
    match &pc.git {
        Some(git) => words += &about_git(git, now),
        None if pc.folder.is_empty() => {
            words += "\n- Git: Dogear doesn't know where the project's folder is. It learns that from the app, if the app says \
                      its `folder` in its live file, or from the person, when they first run a `Run:` command of a test plan.";
        }
        None => {
            let _ = write!(words, "\n- Git: {}", pc.problem);
        }
    }
    words += &about_app(pc.ran.as_ref(), now);
    if let Some(git) = &pc.git {
        words += &uncommitted(git);
    }
    words + "\n"
}

fn about_git(git: &Git, now: DateTime<FixedOffset>) -> String {
    let branch = if git.branch.is_empty() { "none, only a commit is checked out".into() } else { code(&git.branch) };
    let commit = if git.commit.is_empty() { "none yet".into() } else { code(&git.commit) };
    let fetched = git.fetched.map_or_else(
        || "as of the last fetch. When that was isn't known".into(),
        |at| format!("as of the last fetch, {}", when(at, now)),
    );
    let remote = match (git.upstream.as_str(), git.ahead, git.behind) {
        ("", ..) => "the branch follows none, so it may not be pushed".into(),
        (upstream, Some(0), Some(0)) => format!("the same as {}, {fetched}", code(upstream)),
        (upstream, Some(ahead), Some(behind)) => {
            format!("{} ahead of {} and {behind} behind it, {fetched}", commits(ahead), code(upstream))
        }
        (upstream, ..) => format!("{} isn't there any more, {fetched}", code(upstream)),
    };
    format!("\n- Branch: {branch}\n- Commit: {commit}\n- Remote: {remote}")
}

fn about_app(ran: Option<&Ran>, now: DateTime<FixedOffset>) -> String {
    let Some(ran) = ran else {
        return "\n- App: Dogear hasn't seen it run yet. It only sees that while it's open, and if the app keeps a live file."
            .into();
    };
    let version = if ran.version.is_empty() {
        "it doesn't say its version".into()
    } else {
        format!("version {}", code(&ran.version))
    };
    let mut words = format!("\n- App: {version}, last seen running {}", when(ran.at, now));
    if !ran.commit.is_empty() {
        let _ = write!(words, ", made from commit {}", code(&ran.commit));
    }
    if !ran.built_at.is_empty() {
        let _ = write!(words, ", built at {}", start(&ran.built_at));
    }
    words
}

fn uncommitted(git: &Git) -> String {
    let mut words = match git.uncommitted {
        0 => return "\n\nEverything is committed.".into(),
        1 => "\n\n1 file isn't committed:\n".to_string(),
        count => format!("\n\n{count} files aren't committed:\n"),
    };
    for name in &git.files {
        let _ = write!(words, "\n- {name}");
    }
    let more = git.uncommitted.saturating_sub(git.files.len());
    if more > 0 {
        let _ = write!(words, "\n- And {more} more.");
    }
    words
}

fn code(name: &str) -> String {
    format!("`{}`", start(name))
}

fn commits(count: u32) -> String {
    if count == 1 { "1 commit".into() } else { format!("{count} commits") }
}

/// An AI doesn't always know what time it is, so this says how long ago it was too.
fn when(at: DateTime<FixedOffset>, now: DateTime<FixedOffset>) -> String {
    let ago = now - at;
    let count = |count: i64, what: &str| format!("{count} {what}{} ago", if count == 1 { "" } else { "s" });
    let ago = match (ago.num_minutes(), ago.num_hours(), ago.num_days()) {
        (..=0, ..) => "just now".into(),
        (minutes, 0, _) => count(minutes, "minute"),
        (_, hours, 0) => count(hours, "hour"),
        (.., days) => count(days, "day"),
    };
    format!("{ago} ({})", at.format("%Y-%m-%d %H:%M %:z"))
}

#[cfg(test)]
#[path = "pc_tests.rs"]
mod tests;
