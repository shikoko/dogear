//! Keeps what's on this PC for each project (notes/src/on_pc.rs) while Dogear is open: which version of the app ran last, and
//! for the cloud copy and the shared projects, how git is in the project's folder. An AI on this PC asks git itself
//! (notes/src/mcp/pc.rs). Nothing here changes anything in a project's folder.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use chrono::{DateTime, FixedOffset, Local};
use serde_json::{Map, Value};
use tauri::{AppHandle, Manager};

use crate::git::Places;
use crate::on_pc::{self, All, Ran};
use crate::state::Dogear;
use crate::{running, target, told};

const LOOK_EVERY: Duration = Duration::from_secs(10);
/// How often git is asked when nothing seems to have changed. A file that you're working on doesn't show in any other way.
const EVERY: Duration = Duration::from_secs(on_pc::EVERY.num_seconds().unsigned_abs());
/// How long it's left alone after it was asked, whatever changed: this, or this many times as long as it took. In a large
/// project it has a lot of files to look at, and you may be playing.
const REST: Duration = Duration::from_secs(30);
const TIMES: u32 = 20;

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let dogear = app.state::<Dogear>();
        let mut watch = Watch::new(on_pc::all(dogear.store.root()));
        loop {
            let settings = dogear.settings();
            let live = told::live_folder().map(|live| running::listed(&live, &settings, target::program));
            watch.apps(live.unwrap_or_default(), Local::now().fixed_offset());
            let copied = {
                let known = dogear.cloud.known();
                let shared =
                    known.kept.shared.iter().map(|it| &it.here).filter(|here| !known.kept.projects.contains(here));
                known.kept.projects.iter().chain(shared).cloned().collect::<Vec<_>>()
            };
            watch.folders(&copied, &settings.folders);
            watch.keep(dogear.store.root());
            thread::sleep(LOOK_EVERY);
        }
    });
}

struct Watch {
    all: All,
    /// What's in the file, and since when.
    kept: All,
    written: Instant,
    /// It has to be in the file now. Otherwise a time that's different can wait.
    is_due: bool,
    /// The apps that are running, by their process ids, in the order they started.
    running: Vec<u32>,
    asked: HashMap<String, Asked>,
}

/// When git was asked about a project, and how its files were then.
struct Asked {
    at: Instant,
    rest: Duration,
    stamp: Vec<Option<SystemTime>>,
}

impl Watch {
    fn new(all: All) -> Self {
        let kept = all.clone();
        Self { all, kept, written: Instant::now(), is_due: false, running: Vec::new(), asked: HashMap::new() }
    }

    /// Remembers which version of each project's app is running. If there are several, it's the one that started last.
    fn apps(&mut self, now: Vec<(u32, String, Map<String, Value>)>, at: DateTime<FixedOffset>) {
        let before = self.running.len();
        self.running.retain(|pid| now.iter().any(|(it, ..)| it == pid));
        // The last time it was seen is the one that stays.
        self.is_due |= self.running.len() < before;
        for (pid, ..) in &now {
            if !self.running.contains(pid) {
                self.running.push(*pid);
            }
        }
        let started = |pid: &u32| self.running.iter().position(|it| it == pid);
        let last: BTreeMap<_, _> = {
            let mut now: Vec<_> = now.iter().collect();
            now.sort_by_key(|(pid, ..)| started(pid));
            now.into_iter().map(|(_, project, said)| (project, said)).collect()
        };
        for (project, said) in last {
            let pc = self.all.entry(project.clone()).or_default();
            let mut ran = Ran::now(said, at);
            if let Some(before) = pc.ran.take() {
                if ran.folder.is_empty() {
                    ran.folder = before.folder.clone();
                }
                self.is_due |= ran != Ran { at, ..before };
            } else {
                self.is_due = true;
            }
            pc.ran = Some(ran);
        }
    }

    /// Asks git about the projects that are copied to the cloud, if it's time. `chosen` are the folders you chose.
    fn folders(&mut self, copied: &[String], chosen: &BTreeMap<String, String>) {
        let copied: HashSet<_> = copied.iter().collect();
        for (project, pc) in self.all.iter_mut().filter(|(project, _)| !copied.contains(project)) {
            // What isn't read any more isn't kept either.
            if pc.at.take().is_some() {
                (pc.folder, pc.git, pc.problem) = Default::default();
                self.asked.remove(project);
                self.is_due = true;
            }
        }
        for project in copied {
            let pc = self.all.entry(project.clone()).or_default();
            let folder = pc.place(chosen.get(project));
            let stamp =
                |upstream: &str| Places::of(Path::new(&folder)).map(|git| git.stamp(upstream)).unwrap_or_default();
            let upstream =
                |git: &Option<crate::on_pc::Git>| git.as_ref().map(|git| git.upstream.clone()).unwrap_or_default();
            if let Some(asked) = self.asked.get(project) {
                let is_same = || folder == pc.folder && stamp(&upstream(&pc.git)) == asked.stamp;
                let since = asked.at.elapsed();
                if since < asked.rest || (since < EVERY && is_same()) {
                    continue;
                }
            }
            let begun = Instant::now();
            pc.read(folder.clone());
            let rest = (begun.elapsed() * TIMES).clamp(REST, EVERY);
            let stamp = stamp(&upstream(&pc.git));
            self.asked.insert(project.clone(), Asked { at: Instant::now(), rest, stamp });
            self.is_due = true;
        }
    }

    /// Writes it down for the AIs and the cloud copy. If that fails, it's tried again the next time.
    fn keep(&mut self, root: &Path) {
        let is_old = self.written.elapsed() >= EVERY && self.all != self.kept;
        if (self.is_due || is_old) && on_pc::save(root, &self.all).is_ok() {
            self.kept = self.all.clone();
            self.written = Instant::now();
            self.is_due = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn at(minute: u32) -> DateTime<FixedOffset> {
        DateTime::parse_from_rfc3339(&format!("2026-12-28T20:{minute:02}:00+02:00")).unwrap()
    }

    fn app(pid: u32, project: &str, version: &str) -> (u32, String, Map<String, Value>) {
        let said = json!({ "version": version, "folder": "D:\\Town" });
        (pid, project.into(), said.as_object().unwrap().clone())
    }

    fn ran(watch: &Watch, project: &str) -> (String, DateTime<FixedOffset>) {
        let ran = watch.all[project].ran.clone().unwrap();
        (ran.version, ran.at)
    }

    /// Whether it was written down.
    fn is_kept(watch: &mut Watch, root: &Path) -> bool {
        let _ = std::fs::remove_file(root.join(".pc.json"));
        watch.keep(root);
        !on_pc::all(root).is_empty()
    }

    #[test]
    fn the_app_that_started_last_is_the_one() {
        let mut watch = Watch::new(All::new());
        watch.apps(vec![app(9, "Town", "1.4"), app(5, "Diary", "2")], at(1));
        watch.apps(vec![app(3, "Town", "1.5"), app(9, "Town", "1.4")], at(2));
        assert_eq!((ran(&watch, "Town"), ran(&watch, "Diary")), (("1.5".into(), at(2)), ("2".into(), at(1))));
        // The older one is still open.
        watch.apps(vec![app(9, "Town", "1.4")], at(3));
        assert_eq!(ran(&watch, "Town"), ("1.4".into(), at(3)));
        watch.apps(Vec::new(), at(4));
        assert_eq!(ran(&watch, "Town"), ("1.4".into(), at(3)));
        // One that doesn't say its folder is in the same one as before.
        let said = json!({ "version": "1.6" }).as_object().unwrap().clone();
        watch.apps(vec![(4, "Town".into(), said)], at(5));
        assert_eq!(watch.all["Town"].place(None), "D:\\Town");
        assert_eq!(watch.all["Town"].place(Some(&"E:\\Town".into())), "E:\\Town");
    }

    #[test]
    fn its_written_when_something_changed_and_not_all_the_time() {
        let root = tempfile::tempdir().unwrap();
        let mut watch = Watch::new(All::new());
        assert!(!is_kept(&mut watch, root.path()));
        watch.apps(vec![app(1, "Town", "1.4")], at(1));
        assert!(is_kept(&mut watch, root.path()));
        watch.apps(vec![app(1, "Town", "1.4")], at(2));
        assert!(!is_kept(&mut watch, root.path()), "only the time is different");
        watch.apps(Vec::new(), at(3));
        assert!(is_kept(&mut watch, root.path()), "it was closed");
        assert_eq!(on_pc::all(root.path())["Town"].ran.as_ref().unwrap().at, at(2));
        watch.apps(Vec::new(), at(4));
        assert!(!is_kept(&mut watch, root.path()));
        watch.apps(vec![app(2, "Town", "1.5")], at(5));
        assert!(is_kept(&mut watch, root.path()));
    }

    #[test]
    fn only_the_folders_of_copied_projects_are_read() {
        let folder = tempfile::tempdir().unwrap();
        let place = folder.path().display().to_string();
        let chosen = BTreeMap::from([("Town".to_string(), place.clone()), ("Diary".to_string(), place.clone())]);
        let mut watch = Watch::new(All::new());
        watch.folders(&["Town".into(), "Unknown".into()], &chosen);
        assert!(!watch.all.contains_key("Diary") && watch.all["Unknown"].folder.is_empty());
        let town = watch.all["Town"].clone();
        assert!(town.folder == place && town.problem.starts_with("There's no git in "), "{town:?}");
        // Not again right away, unless its time has come.
        watch.folders(&["Town".into()], &chosen);
        assert_eq!(watch.all["Town"].at, town.at);
        let long_ago = Instant::now().checked_sub(REST).unwrap();
        watch.asked.get_mut("Town").unwrap().at = long_ago;
        watch.folders(&["Town".into()], &chosen);
        assert_eq!(watch.all["Town"].at, town.at, "nothing changed");
        std::fs::create_dir(folder.path().join(".git")).unwrap();
        std::fs::write(folder.path().join(".git/HEAD"), "").unwrap();
        watch.folders(&["Town".into()], &chosen);
        assert_ne!(watch.all["Town"].at, town.at);
        // Turned off, nothing about it stays.
        watch.folders(&[], &chosen);
        assert_eq!(watch.all["Town"], on_pc::OnPc::default());
        assert!(watch.is_due);
    }
}
