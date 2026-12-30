//! What has to be true before a step's command runs: a program is closed, or a branch or a commit is checked out. An agent
//! writes it after `Needs:`, above the `Run:` that it's for. Dogear only looks. It never closes a program and never changes
//! git: you do that.

use serde::{Deserialize, Serialize};

use crate::on_pc::CheckedOut;
use crate::plan::{Plan, Step};
use crate::plan_check::Mistake;
use crate::plan_parts::{Part, What};
use crate::plan_step::{linked, said_aside};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Closed,
    Branch,
    Commit,
}

/// One thing that has to be true.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Need {
    pub kind: Kind,
    /// The branch, the start of the commit, or what to call the program: "Unreal".
    pub name: String,
    /// The program's file name: "UnrealEditor.exe". Empty for the others.
    #[serde(default)]
    pub program: String,
}

/// Whether it's true now, in words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Found {
    pub met: bool,
    pub words: String,
}

const PROGRAM: &str = ".exe";
/// Git shows at least this much of a commit, and a shorter one can be several.
const SHORTEST_COMMIT: usize = 7;
const LONGEST_COMMIT: usize = 64;

/// "closed Unreal (UnrealEditor.exe)", "branch feature/rain" or "commit 3f9c2b7". None if it's anything else, as Dogear
/// can't look at that.
pub(crate) fn need_in(words: &str) -> Option<Need> {
    let words = words.trim().trim_end_matches('.').replace('`', "");
    let (kind, about) = words.split_once(char::is_whitespace)?;
    let about = about.trim();
    let is_one = !about.contains(char::is_whitespace);
    match kind.to_lowercase().trim_end_matches(':') {
        "closed" => {
            let (name, program) = match about.strip_suffix(')').and_then(|it| it.split_once('(')) {
                Some((name, program)) => (name.trim(), program.trim()),
                None => ("", about),
            };
            let bare = program.len().checked_sub(PROGRAM.len()).and_then(|at| program.split_at_checked(at));
            let (bare, _) = bare.filter(|(bare, end)| !bare.is_empty() && end.eq_ignore_ascii_case(PROGRAM))?;
            // Windows gives a program's name without its folder, so one with a folder would never be found.
            let is_name = !program.contains(['\\', '/', ',', '*', ':']);
            let name = if name.is_empty() { bare } else { name };
            is_name.then(|| Need { kind: Kind::Closed, name: name.into(), program: program.into() })
        }
        "branch" if is_one => Some(Need { kind: Kind::Branch, name: about.into(), program: String::new() }),
        "commit" if is_one => {
            let is_commit = (SHORTEST_COMMIT..=LONGEST_COMMIT).contains(&about.len())
                && about.bytes().all(|letter| letter.is_ascii_hexdigit());
            is_commit.then(|| Need { kind: Kind::Commit, name: about.to_lowercase(), program: String::new() })
        }
        _ => None,
    }
}

/// What this command of the step needs: all that's written above it. If the step has the same command twice, the last one
/// counts, so that nothing is passed over.
pub fn before<'a>(step: &'a Step, command: &str) -> impl Iterator<Item = &'a Need> {
    let runs = |part: &Part| part.what == What::Run && part.commands.iter().any(|it| it == command);
    let at = step.parts.iter().rposition(runs).unwrap_or_default();
    step.parts[..at].iter().filter_map(|part| part.need.as_ref())
}

impl Need {
    /// `is_open` says whether a program is running, by its file name in small letters. `code` is what's checked out, or why
    /// that isn't known. What isn't known isn't true.
    pub fn look(
        &self,
        is_open: impl Fn(&str) -> Result<bool, String>,
        code: impl Fn() -> Result<CheckedOut, String>,
    ) -> Found {
        let looked = match self.kind {
            Kind::Closed => is_open(&self.program.to_lowercase()).map(|open| self.closed(open)),
            Kind::Branch => code().map(|code| self.on_branch(&code)),
            Kind::Commit => code().map(|code| self.at_commit(&code)),
        };
        looked.unwrap_or_else(|words| Found { met: false, words })
    }

    fn closed(&self, open: bool) -> Found {
        let name = &self.name;
        let words = if open { format!("{name} is still open. Close it first.") } else { format!("{name} is closed.") };
        Found { met: !open, words }
    }

    fn on_branch(&self, code: &CheckedOut) -> Found {
        let wanted = &self.name;
        let met = code.branch == *wanted;
        let words = match code.branch.as_str() {
            _ if met => format!("The code is on {wanted}."),
            "" => format!("The code isn't on a branch now, and this needs {wanted}."),
            other => format!("The code is on {other}, and this needs {wanted}."),
        };
        Found { met, words }
    }

    fn at_commit(&self, code: &CheckedOut) -> Found {
        let wanted = short(&self.name);
        let met = code.commit.starts_with(&self.name);
        let words = match code.commit.as_str() {
            _ if met => format!("The code is at commit {wanted}."),
            "" => format!("The code has no commit yet, and this needs {wanted}."),
            other => format!("The code is at commit {}, and this needs {wanted}.", short(other)),
        };
        Found { met, words }
    }
}

fn short(commit: &str) -> &str {
    commit.get(..SHORTEST_COMMIT).unwrap_or(commit)
}

const HOW: &str = "Dogear can look at three things. Write one of them after \"Needs:\": `closed Unreal (UnrealEditor.exe)` with \
                   the program's file name, `branch feature/rain`, or `commit 3f9c2b7` with at least 7 letters of it. \
                   Another one gets its own line.";

/// What's wrong with what comes after `Needs:`, for whoever wrote it. A note or a reason to test again on its line is about
/// the step.
pub(crate) fn mistake(said: &str) -> Option<String> {
    let said = said_aside(&linked(said).0, "again").0;
    (!said.is_empty() && need_in(&said).is_none()).then(|| HOW.to_string())
}

/// The ones that no command comes after, so nothing would look at them.
pub(crate) fn mistakes(plan: &Plan) -> Vec<Mistake> {
    let lost = |step: &&Step| {
        let needs = step.parts.iter().rposition(|part| part.need.is_some());
        needs.is_some_and(|at| !step.parts[at..].iter().any(|part| part.what == What::Run))
    };
    let words = "\"Needs:\" is about the commands under it, and this step has no `Run:` after it. Put it above the `Run:` \
                 that it's for.";
    let mut found: Vec<_> =
        plan.steps().filter(lost).map(|step| Mistake { line: step.lines.start + 1, words: words.into() }).collect();
    // A step that checks several notes is one for each.
    found.dedup();
    found
}

#[cfg(test)]
#[path = "plan_before_tests.rs"]
mod tests;
