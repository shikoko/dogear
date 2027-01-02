//! A test run: Dogear does the steps of a test plan by itself in the app, once you've pressed the button, and films each
//! one. Only the last run of a plan is kept, in `plans/<name>.run`: `run.json` for what happened, and its films, pictures
//! and what the app wrote in its log. It isn't with your answers, as it never is one: it only shows what happened. A run
//! can also be of one step. Then the other steps keep what the run before did there.

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use chrono::{DateTime, FixedOffset, Local, TimeDelta};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::names::is_plain;
use crate::note::{nobody, person};
use crate::plan::{Plan, Step};
use crate::plans::ListedPlan;
use crate::printed::{Line, Printed, lines_of};
use crate::run_speed::Speed;
use crate::runs::was_at;
use crate::store::{Store, write_whole};

/// What the folder's name ends in, after the plan's.
pub(crate) const RUN: &str = "run";
pub(crate) const ABOUT: &str = "run.json";

/// How long the films are in the cloud copy. They're big, and a plan stays there for good.
const IN_THE_CLOUD: TimeDelta = TimeDelta::days(30);
/// How many of the log's lines that say error are in `run.json`, and how many letters of each. The rest is in the log.
const MOST_ERRORS: usize = 5;
const LONGEST_ERROR: usize = 200;

/// Why a run ended before its last step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Cut {
    /// The app did.
    Closed,
    /// The app didn't answer any more.
    Hung,
    /// You stopped it.
    Stopped,
    /// Dogear was closed.
    Quit,
}

/// A command that the run gave to the app, or a place it went to, and what came of it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RanCommand {
    pub command: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub place: bool,
    /// Why the app didn't do it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub refused: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub said: String,
    /// For a `Check:` line: what it should say, and whether it did.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub should: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub right: Option<bool>,
    /// For a `Write down:` line: what it said is there to be read.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub written: bool,
    /// For a `Wait until:` line: how many seconds it took.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waited: Option<u32>,
    /// For a `Repeat:` line: how many times the app did it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub times: Option<u32>,
}

/// One step of it. The files are by their names.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RanStep {
    /// The key of the step.
    pub step: String,
    /// The app's, if a run of another step has come after this one. Empty if it's the same as the run's.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub version: String,
    pub film: String,
    /// How long that is.
    pub seconds: f64,
    /// How it ended, and the moments of the film for an AI, which can't watch one.
    pub picture: String,
    pub moments: Vec<String>,
    /// Why there's no film.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub unfilmed: String,
    pub commands: Vec<RanCommand>,
    /// The commands that it left out, as the app doesn't run them for Dogear.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub left: Vec<String>,
    /// What the app wrote in its log meanwhile, if it told Dogear where that is, and how many lines there are.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub printed: String,
    pub lines: usize,
    /// How many of those say error, and the first ones.
    pub wrong: usize,
    pub errors: Vec<Line>,
    /// How fast the app ran, if it says so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<Speed>,
}

/// What you start.
#[derive(Clone, Debug, Default)]
pub struct Starts {
    /// The keys of its steps.
    pub of: Vec<String>,
    /// You only chose those, and the other steps keep what they have.
    pub part: bool,
    /// The app's.
    pub version: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TestRun {
    pub at: String,
    /// Empty while it goes on.
    pub ended: String,
    /// The app's.
    pub version: String,
    /// The key of the step it's at, or the last one it was at.
    pub on: String,
    /// The keys of the steps that it does. Empty in one from before Dogear kept that.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub of: Vec<String>,
    /// You only chose those, so what the other steps have is from an earlier run.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub part: bool,
    /// Its steps are over, and the app is bringing your story back.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub back: bool,
    pub steps: Vec<RanStep>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cut: Option<Cut>,
    /// Who started it, by their number in a shared project (who.rs).
    #[serde(skip_serializing_if = "nobody", deserialize_with = "person")]
    pub by: u32,
    /// Where its files are. Only for the windows: it isn't kept.
    #[serde(skip_deserializing, skip_serializing_if = "is_nowhere")]
    pub folder: PathBuf,
}

fn is_nowhere(folder: &Path) -> bool {
    folder.as_os_str().is_empty()
}

impl RanStep {
    pub(crate) fn files(&self) -> impl Iterator<Item = &String> {
        let all = [&self.film, &self.picture, &self.printed].into_iter().chain(&self.moments);
        all.filter(|name| !name.is_empty())
    }

    /// Something in it went another way than it should have.
    pub fn is_odd(&self) -> bool {
        self.wrong > 0 || self.commands.iter().any(|it| it.right == Some(false) || !it.refused.is_empty())
    }
}

impl TestRun {
    fn read(folder: &Path) -> Option<Self> {
        let text = fs::read_to_string(folder.join(ABOUT)).ok()?;
        let mut run: Self = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
        for step in &mut run.steps {
            // In a shared project others write it too, and no name can lead out of the folder.
            for name in [&mut step.film, &mut step.picture, &mut step.printed] {
                if !is_plain(name) {
                    name.clear();
                }
            }
            step.moments.retain(|name| is_plain(name));
        }
        Some(run)
    }

    fn write(&self, folder: &Path) -> Result<()> {
        write_whole(&folder.join(ABOUT), &serde_json::to_vec_pretty(&Self { folder: PathBuf::new(), ..self.clone() })?)
    }

    pub fn is_going(&self) -> bool {
        self.ended.is_empty()
    }

    pub(crate) fn began(&self) -> Option<DateTime<FixedOffset>> {
        DateTime::parse_from_rfc3339(&self.at).ok()
    }

    pub(crate) fn has(&self, file: &str) -> bool {
        self.steps.iter().flat_map(RanStep::files).any(|name| name == file)
    }

    /// This run did it, and not one before.
    pub fn is_new(&self, ran: &RanStep) -> bool {
        self.of.is_empty() || self.of.contains(&ran.step)
    }

    /// What it did at this step.
    pub fn at_step(&self, step: &Step) -> Option<&RanStep> {
        self.steps.iter().find(|ran| was_at(&ran.step, step))
    }

    /// What the steps have that a new run leaves alone.
    fn others(self, new: &Starts) -> Vec<RanStep> {
        let Self { version, steps, .. } = self;
        let others = steps.into_iter().filter(|ran| !new.of.contains(&ran.step));
        let in_its_version = |ran: RanStep| match ran.version.is_empty() && version != new.version {
            true => RanStep { version: version.clone(), ..ran },
            false => ran,
        };
        others.map(in_its_version).collect()
    }

    /// The agent can have written a step in other words since, so each gets the key that it has now.
    fn follow(&mut self, plan: &Plan) {
        let now = |key: &str| plan.steps().find(|step| was_at(key, step)).map(|step| step.key.clone());
        let steps = self.steps.iter_mut().map(|ran| &mut ran.step);
        for key in steps.chain(&mut self.of).chain([&mut self.on]) {
            if let Some(now) = now(key) {
                *key = now;
            }
        }
    }
}

/// Two PCs have another run of the same plan: the newer one, or the one that knows more of the same.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn both(here: &str, there: &str) -> Result<String> {
    let how_new = |text: &str| -> Result<_> {
        let run: TestRun = serde_json::from_str(text.trim_start_matches('\u{feff}'))?;
        Ok((run.began(), run.steps.len(), run.cut != Some(Cut::Quit), !run.is_going()))
    };
    Ok(if how_new(here)? > how_new(there)? { here } else { there }.to_string())
}

/// The last run of the plan in this file, with its steps' keys as they are now.
pub(crate) fn of_plan(plan: &Plan, file: &Path) -> Option<TestRun> {
    let folder = file.with_extension(RUN);
    let mut run = TestRun::read(&folder)?;
    run.follow(plan);
    run.folder = folder;
    Some(run)
}

/// Writes what the app put in its log while it was at a step, and what there is to know about that.
pub fn keep_printed(folder: &Path, name: &str, log: &[u8], ran: &mut RanStep) -> Result<()> {
    let file = folder.join(name);
    let mut printed = Printed::new(File::create(&file)?);
    printed.take(log)?;
    let whole = printed.finish()?;
    if whole.lines == 0 {
        fs::remove_file(&file)?;
        return Ok(());
    }
    (ran.printed, ran.lines, ran.wrong) = (name.to_string(), whole.lines, whole.errors.len());
    for number in whole.errors.into_iter().take(MOST_ERRORS) {
        let text = lines_of(&file, number, 1)?.concat().chars().take(LONGEST_ERROR).collect();
        ran.errors.push(Line { number, text, error: true });
    }
    Ok(())
}

impl Store {
    pub fn run_folder(&self, project: &str, name: &str) -> Result<PathBuf> {
        Ok(self.plan_file(project, name)?.with_extension(RUN))
    }

    /// Starts a new one, in the place of the last. Gives the folder for its files.
    pub fn begin_test_run(&self, project: &str, name: &str, starts: Starts, now: DateTime<Local>) -> Result<PathBuf> {
        let folder = self.run_folder(project, name)?;
        let last = if starts.part { self.plan(project, name)?.run } else { None };
        let _turn = self.turn_to_answer();
        fs::create_dir_all(&folder)?;
        let steps = last.map(|last| last.others(&starts)).unwrap_or_default();
        let Starts { of, part, version } = starts;
        let by = self.who(project).me;
        let run = TestRun { at: now.to_rfc3339(), version, of, part, by, steps, ..TestRun::default() };
        run.write(&folder)?;
        // A film that's still open somewhere can't be deleted, and goes the next time.
        for file in fs::read_dir(&folder)?.flatten() {
            let name = file.file_name();
            if name != ABOUT && !name.to_str().is_some_and(|name| run.has(name)) {
                let _ = fs::remove_file(file.path());
            }
        }
        Ok(folder)
    }

    fn change_test_run(&self, project: &str, name: &str, change: impl FnOnce(&mut TestRun)) -> Result<()> {
        let folder = self.run_folder(project, name)?;
        let _turn = self.turn_to_answer();
        let mut run = TestRun::read(&folder).ok_or_else(|| Error::said("The test run isn't there any more."))?;
        change(&mut run);
        run.write(&folder)
    }

    /// It's at this step now.
    pub fn run_goes_to(&self, project: &str, name: &str, key: &str) -> Result<()> {
        self.change_test_run(project, name, |run| run.on = key.to_string())
    }

    pub fn keep_ran(&self, project: &str, name: &str, ran: RanStep) -> Result<()> {
        self.change_test_run(project, name, |run| {
            run.steps.retain(|it| it.step != ran.step);
            run.steps.push(ran);
        })
    }

    /// There's nothing left to do but bring the story back.
    pub fn run_brings_back(&self, project: &str, name: &str) -> Result<()> {
        self.change_test_run(project, name, |run| run.back = true)
    }

    /// `cut` if it didn't get to its last step.
    pub fn end_test_run(&self, project: &str, name: &str, cut: Option<Cut>, now: DateTime<Local>) -> Result<()> {
        self.change_test_run(project, name, |run| (run.ended, run.cut, run.back) = (now.to_rfc3339(), cut, false))
    }

    /// Dogear was closed while one was going on, and has just started again. Someone else's can still go on.
    pub fn no_test_run_goes_on(&self, now: DateTime<Local>) {
        for plan in self.plans() {
            let is_mine = |run: &TestRun| run.is_going() && run.by == self.who(&plan.project).me;
            if plan.run.as_ref().is_some_and(is_mine) {
                // It's only for showing. The next start tries it again.
                let _ = self.end_test_run(&plan.project, &plan.name, Some(Cut::Quit), now);
            }
        }
    }

    /// The names of the files of a plan's last run that go to the cloud copy. They're in the run's folder.
    pub fn run_files_to_send(&self, plan: &ListedPlan) -> Vec<String> {
        let since = Local::now() - IN_THE_CLOUD;
        let is_new = |run: &&TestRun| run.began().is_some_and(|at| at > since);
        let steps = plan.run.iter().filter(is_new).flat_map(|run| &run.steps);
        steps.flat_map(RanStep::files).cloned().collect()
    }
}

#[cfg(test)]
#[path = "test_run_tests.rs"]
mod tests;
