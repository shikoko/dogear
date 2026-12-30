//! Reads how git is in a project's folder: the branch, the commit, how far that is from the remote, and the names of the
//! files that aren't committed. It only ever reads. It asks git one thing, `git status`, in a way that writes nothing in the
//! folder and asks no other computer.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use chrono::{DateTime, FixedOffset, Local};

use crate::error::{Error, Result};
use crate::on_pc::{CheckedOut, Git};

/// How many names of files are given. There can be thousands, after a folder that git should ignore.
const NAMES: usize = 50;
/// A large project on a slow disk takes a few seconds.
const PATIENCE: Duration = Duration::from_secs(60);
const LOOK_EVERY: Duration = Duration::from_millis(20);
/// Set in a hook, for one, and then git would look at another project than the one in the folder.
const ELSEWHERE: [&str; 5] = ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR", "GIT_OBJECT_DIRECTORY"];

/// Where git keeps what it knows about a folder.
pub struct Places {
    /// The folder's own: which branch it's on.
    own: PathBuf,
    /// What it shares with its other worktrees. The same one, if it has none.
    shared: PathBuf,
}

impl Places {
    /// None if there's no git in this folder, or in one it's inside.
    pub fn of(folder: &Path) -> Option<Self> {
        if !folder.is_absolute() {
            return None;
        }
        let mut own = folder.ancestors().map(|folder| folder.join(".git")).find(|git| git.exists())?;
        // In a worktree it's a file that says where the real one is.
        if own.is_file() {
            let text = fs::read_to_string(&own).ok()?;
            own = own.with_file_name(text.trim().trim_start_matches("gitdir:").trim());
        }
        let shared = fs::read_to_string(own.join("commondir")).map_or_else(|_| own.clone(), |to| own.join(to.trim()));
        Some(Self { own, shared })
    }

    /// The branch and the commit that are checked out. It only reads git's own files, so it takes no time.
    fn checked_out(&self) -> std::io::Result<CheckedOut> {
        let head = fs::read_to_string(self.own.join("HEAD"))?;
        let Some(name) = head.trim().strip_prefix("ref: ") else {
            return Ok(CheckedOut { branch: String::new(), commit: head.trim().into() });
        };
        // Git puts the ones that haven't changed for some time together in one file.
        let packed = || {
            let all = fs::read_to_string(self.shared.join("packed-refs")).unwrap_or_default();
            all.lines().find_map(|line| Some(line.strip_suffix(name)?.strip_suffix(' ')?.to_string()))
        };
        let commit = fs::read_to_string(self.shared.join(name)).ok().or_else(packed).unwrap_or_default();
        let branch = name.strip_prefix("refs/heads/").unwrap_or(name).into();
        Ok(CheckedOut { branch, commit: commit.trim().into() })
    }

    /// When git last got something from the remote. A fetch that failed leaves the file empty.
    fn fetched(&self) -> Option<DateTime<FixedOffset>> {
        let at = |git: &PathBuf| {
            let about = fs::metadata(git.join("FETCH_HEAD")).ok().filter(|about| about.len() > 0)?;
            about.modified().ok()
        };
        [&self.own, &self.shared].into_iter().filter_map(at).max().map(|at| DateTime::<Local>::from(at).fixed_offset())
    }

    /// Something else after a commit, a pull, a fetch, a push or another branch. It costs nothing to ask, unlike `read`.
    pub fn stamp(&self, upstream: &str) -> Vec<Option<SystemTime>> {
        let own = ["HEAD", "index", "logs/HEAD", "FETCH_HEAD"].map(|name| self.own.join(name));
        let remote = format!("refs/remotes/{upstream}");
        let shared = ["packed-refs", "FETCH_HEAD", remote.as_str()].map(|name| self.shared.join(name));
        let changed = |file: PathBuf| fs::metadata(file).and_then(|about| about.modified()).ok();
        own.into_iter().chain(shared).map(changed).collect()
    }
}

/// How git is in this folder now.
pub fn read(folder: &Path) -> Result<Git> {
    let places = Places::of(folder).ok_or_else(|| no_git(folder))?;
    let mut git = understood(&status(folder)?);
    git.fetched = places.fetched();
    Ok(git)
}

/// Which branch and commit are checked out in this folder now.
pub fn checked_out(folder: &Path) -> Result<CheckedOut> {
    let places = Places::of(folder).ok_or_else(|| no_git(folder))?;
    let found = places.checked_out();
    found.map_err(|problem| Error::said(format!("Git couldn't be read in {}: {problem}", folder.display())))
}

fn no_git(folder: &Path) -> Error {
    Error::said(format!("There's no git in {}.", folder.display()))
}

fn status(folder: &Path) -> Result<Vec<u8>> {
    // Git LFS copies each file that it compares to its own folder in the project. Here it gets another one.
    let aside = tempfile::tempdir()?;
    let mut git = Command::new("git");
    // Without this it writes down in the project what it found out.
    git.arg("--no-optional-locks")
        // A program that git would leave running, to be told of changes.
        .args(["-c", "core.fsmonitor=false"])
        .args(["-c", &format!("lfs.storage={}", aside.path().display())])
        .args(["status", "--porcelain=v2", "--branch", "--ahead-behind", "--untracked-files=all", "--no-renames", "-z"])
        .current_dir(folder)
        // Git gets what's missing in a partial clone when it needs it.
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for name in ELSEWHERE {
        git.env_remove(name);
    }
    quietly(&mut git);
    let (worked, said, problem) = run(git, PATIENCE)?;
    if worked {
        return Ok(said);
    }
    let problem = String::from_utf8_lossy(&problem);
    let line = problem.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or("it didn't say why");
    Err(Error::said(format!("Git couldn't be read in {}: {line}", folder.display())))
}

/// Without a window, and after everything else that wants the processor, like a game.
#[cfg(windows)]
fn quietly(git: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
    git.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
}

#[cfg(not(windows))]
fn quietly(_: &mut Command) {}

/// Whether it worked, what it printed, and its errors.
fn run(mut command: Command, patience: Duration) -> Result<(bool, Vec<u8>, Vec<u8>)> {
    let begun = Instant::now();
    let mut child = command.spawn().map_err(|problem| match problem.kind() {
        std::io::ErrorKind::NotFound => Error::said("Git isn't on this computer, or Windows doesn't find it."),
        _ => Error::said(format!("Git couldn't be started: {problem}")),
    })?;
    // Both are read meanwhile, or it would wait for that once it has printed a lot.
    let (printed, errors) = (all_of(child.stdout.take()), all_of(child.stderr.take()));
    let ended = loop {
        if let Some(ended) = child.try_wait()? {
            break ended;
        }
        if begun.elapsed() > patience {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Error::said(format!("Git took longer than {} seconds.", patience.as_secs())));
        }
        thread::sleep(LOOK_EVERY);
    };
    Ok((ended.success(), printed.join().unwrap_or_default(), errors.join().unwrap_or_default()))
}

fn all_of(from: Option<impl Read + Send + 'static>) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut from) = from {
            let _ = from.read_to_end(&mut bytes);
        }
        bytes
    })
}

/// What `git status --porcelain=v2 --branch -z` says.
fn understood(said: &[u8]) -> Git {
    let mut git = Git::default();
    let said = String::from_utf8_lossy(said);
    let mut lines = said.split('\0');
    while let Some(line) = lines.next() {
        if let Some(about) = line.strip_prefix("# branch.") {
            match about.split_once(' ') {
                // One without a commit says "(initial)", and one that isn't on a branch "(detached)".
                Some(("oid", commit)) if !commit.starts_with('(') => git.commit = commit.into(),
                Some(("head", branch)) if branch != "(detached)" => git.branch = branch.into(),
                Some(("upstream", upstream)) => git.upstream = upstream.into(),
                Some(("ab", counts)) => {
                    let mut counts = counts.split(' ').map(|it| it.trim_start_matches(['+', '-']).parse().ok());
                    (git.ahead, git.behind) = (counts.next().flatten(), counts.next().flatten());
                }
                _ => {}
            }
            continue;
        }
        // Before the name there are the file's modes and hashes. How many depends on the kind of line.
        let (fields, conflict) = match line.as_bytes().first() {
            Some(b'1') => (9, false),
            Some(b'2') => (10, false),
            Some(b'u') => (11, true),
            Some(b'?') => (2, false),
            _ => continue,
        };
        let parts: Vec<_> = line.splitn(fields, ' ').collect();
        let (Some(kind), Some(name)) = (parts.get(1), parts.get(fields - 1)) else { continue };
        if fields == 10 {
            // The name it had before comes after it.
            lines.next();
        }
        git.uncommitted += 1;
        if git.files.len() < NAMES {
            let what = match (conflict, fields) {
                (true, _) => "in conflict",
                (_, 2) => "new",
                _ if kind.contains('D') => "deleted",
                _ if kind.contains('A') => "new",
                _ => "changed",
            };
            let name: String = name.chars().map(|letter| if letter.is_control() { ' ' } else { letter }).collect();
            git.files.push(format!("{name} ({what})"));
        }
    }
    git
}

#[cfg(test)]
#[path = "git_tests.rs"]
mod tests;
