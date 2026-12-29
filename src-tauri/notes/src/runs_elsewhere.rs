//! How the commands of a test plan went on the PCs of the others who share the project (shared.rs). It's kept apart from what ran here, as `shared.json` beside
//! `runs.json`, and what a command printed stays on the PC where it ran.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use chrono::DateTime;

use crate::error::Result;
use crate::runs::{Kept, Run, State};
use crate::store::{Store, write_whole};

const FILE: &str = "shared.json";
/// They get other numbers than the ones that ran here, whose number is a file's name.
const FROM: u32 = 1_000_000;

/// The last run of each command, wherever that was, the newest last.
pub(crate) fn newest(all: impl IntoIterator<Item = Run>) -> Vec<Run> {
    let at = |run: &Run| DateTime::parse_from_rfc3339(&run.at).ok();
    let mut newest: Vec<Run> = Vec::new();
    for run in all {
        let same = |it: &&mut Run| (&it.step, &it.command) == (&run.step, &run.command);
        match newest.iter_mut().find(same) {
            Some(known) if at(known) < at(&run) => *known = run,
            Some(_) => {}
            None => newest.push(run),
        }
    }
    newest.sort_by_key(at);
    newest
}

/// The ones that ran somewhere else.
pub(crate) fn read(printed: &Path) -> Vec<Run> {
    let text = fs::read_to_string(printed.join(FILE)).unwrap_or_default();
    let kept: Kept = serde_json::from_str(&text).unwrap_or_default();
    let numbered = kept.runs.into_iter().zip(FROM..);
    numbered.filter(|(run, _)| !run.words.is_empty()).map(|(run, number)| Run { number, ..run }).collect()
}

impl Store {
    /// For the others: how each command went the last time, here or on another PC. `known` is what they have. None if
    /// nothing ran here since. One that's still running isn't in it.
    pub fn runs_to_share(&self, project: &str, name: &str, known: Option<&str>) -> Result<Option<String>> {
        let known: Kept = known.and_then(|text| serde_json::from_str(text).ok()).unwrap_or_default();
        let mut runs = self.runs_away(project, name)?;
        runs.retain(|run| run.state != State::Running);
        let which = |run: &Run| (run.step.clone(), run.command.clone(), run.at.clone());
        let theirs: HashSet<_> = known.runs.iter().map(which).collect();
        if runs.iter().all(|run| run.number >= FROM || theirs.contains(&which(run))) {
            return Ok(None);
        }
        let mut runs = newest(runs.into_iter().chain(known.runs));
        runs.iter_mut().for_each(|run| run.number = 0);
        Ok(Some(serde_json::to_string(&Kept { count: 0, runs })?))
    }

    /// What another PC says of them.
    pub fn take_runs(&self, project: &str, name: &str, text: &str) -> Result<()> {
        serde_json::from_str::<Kept>(text)?;
        let folder = self.printed_folder(project, name)?;
        fs::create_dir_all(&folder)?;
        write_whole(&folder.join(FILE), text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use chrono::Local;

    use super::*;

    fn run(command: &str, minute: u32) -> Run {
        let at = format!("2026-12-29T10:{minute:02}:00+00:00");
        Run { step: "build".into(), command: command.into(), at, state: State::Worked, ..Run::default() }
    }

    fn kept(runs: Vec<Run>) -> String {
        let runs = runs.into_iter().map(|run| Run { words: format!("`{}` worked.", run.command), ..run }).collect();
        serde_json::to_string(&Kept { count: 0, runs }).unwrap()
    }

    #[test]
    fn the_last_run_counts_wherever_it_was() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        let plan = "- Build\n  Run: git pull\n  Run: npm run build";
        let name = store.add_plan("Town", plan, Local::now()).unwrap().name;
        let share = |known: Option<&str>| store.runs_to_share("Town", &name, known).unwrap();
        assert_eq!(share(None), None);
        let there = kept(vec![run("git pull", 1), run("npm run build", 5)]);
        store.take_runs("Town", &name, &there).unwrap();
        assert_eq!(share(Some(&there)), None, "nothing ran here");
        for (command, minute) in [("git pull", 3), ("npm run build", 4)] {
            let (started, _) = store.start_run("Town", &name, run(command, minute)).unwrap();
            assert_eq!(share(Some(&there)).is_some(), minute == 4, "one that's running says nothing yet");
            store.end_run("Town", &name, &Run { state: State::Worked, ..started }).unwrap();
        }
        let runs = store.runs("Town", &name);
        let which: Vec<_> = runs.iter().map(|run| (run.command.as_str(), run.number)).collect();
        assert_eq!(which, [("git pull", 1), ("npm run build", FROM + 1)]);
        let both = share(Some(&there)).unwrap();
        assert!(both.contains("10:03") && both.contains("10:05") && !both.contains("10:04"), "{both}");
        assert_eq!(share(Some(&both)), None, "everyone knows now");
        assert!(store.take_runs("Town", &name, "{").is_err());
    }
}
