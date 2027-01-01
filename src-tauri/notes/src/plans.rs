//! The test plans on disk. Your coding agent writes one as `plans/<name>.md` in a project's folder, or you paste it, and
//! Dogear keeps your answers beside it in `plans/<name>.json`. So neither ever writes over the other.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::{DateTime, Local};
use serde::Serialize;

use crate::error::{Error, Result};
use crate::note::Note;
use crate::plan::{self, Plan, Step};
use crate::plan_answers::{Answer, Answers, stands};
use crate::plan_compare::{self, Checked};
use crate::plan_each::{Each, stands as stands_for};
use crate::plan_end::is_over;
use crate::plan_order::{Part, part_in, part_of};
use crate::plan_pictures::{Picture, of_steps};
use crate::plan_testers::Testers;
use crate::recycle::bin;
use crate::store::{Store, folder_name, folders, is_plain, read as read_note, write_whole};
use crate::test_run::{ABOUT, RUN, TestRun, of_plan};
use crate::who::{Held, Somebody, known};

/// The folder in a project's folder.
const PLANS: &str = "plans";
/// Tells an agent how to write one. It's beside the plans, and isn't one.
pub(crate) const GUIDE: &str = "how-to-write-one";
const GUIDE_WORDS: &str = include_str!("../../../docs/test-plans.md");

/// A plan, your answers, and where it is.
#[derive(Clone, Debug, Serialize)]
pub struct ListedPlan {
    pub project: String,
    /// Its file's name, without the ending.
    pub name: String,
    pub file: PathBuf,
    /// When it was written.
    pub at: String,
    #[serde(flatten)]
    pub plan: Plan,
    /// Its place in its round, or which part its title says it is.
    pub part: Option<Part>,
    /// The key of the step you're on. Empty at the end.
    pub on: String,
    pub answers: BTreeMap<String, Answer>,
    /// What you said last time about steps that have to be tested again. They have no answer now.
    pub before: BTreeMap<String, Answer>,
    /// The pictures you added to steps, by the steps' keys.
    pub pictures: BTreeMap<String, Vec<Picture>>,
    /// What the app said to the steps' `Check:` lines, by the steps' keys.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub checked: BTreeMap<String, Vec<Checked>>,
    /// The last time that Dogear did its steps by itself (test_run.rs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<TestRun>,
    /// The notes you made at each step for the answer it has, or for the next one (plan_noted.rs).
    pub noted: BTreeMap<String, Vec<String>>,
    /// You've been past the page about it, for this version of the app.
    pub begun: bool,
    /// You ended it yourself, and there's nothing new to test in it since.
    pub ended: bool,
    /// Newer ones replace it, and you didn't put it back.
    pub archived: bool,
    /// Why there are no steps, if the file can't be read.
    pub unreadable: String,
    /// Others test in its project too.
    pub shared: bool,
    /// Whoever does git in its project. Nobody if you do it yourself.
    #[serde(rename = "forGit")]
    pub for_git: Vec<Somebody>,
    /// Who is on it, if somebody started it.
    pub held: Option<Held>,
    /// Who tests it.
    pub testers: Testers,
    /// What the others said, if everyone tests it.
    pub each: Option<Each>,
    #[serde(skip)]
    written: Option<SystemTime>,
    /// When you last went to it, or answered a step.
    #[serde(skip)]
    pub(crate) went: Option<SystemTime>,
    /// An answer is still kept under a key that its step had before.
    #[serde(skip)]
    pub(crate) moved: bool,
}

impl ListedPlan {
    /// The step with this key, or that had it before.
    pub fn step(&self, key: &str) -> Option<&Step> {
        let find = |is_it: &dyn Fn(&Step) -> bool| self.plan.steps().find(|step| is_it(step));
        let now = find(&|step| step.key == key).or_else(|| find(&|step| step.is(key)));
        // It checks several notes now, so this is the first of them.
        now.or_else(|| find(&|step| step.whole.iter().any(|whole| whole == key)))
    }

    /// The page of the wiki that a step is about, or else the one that the whole plan is about.
    pub fn page_at(&self, key: &str) -> &str {
        self.step(key).map(|step| step.page.as_str()).filter(|page| !page.is_empty()).unwrap_or(&self.plan.page)
    }

    /// There's something left to do, or to tell the agent.
    pub fn is_live(&self) -> bool {
        !self.archived && !self.ended && (!self.is_finished() || self.all_answers().any(|answer| !answer.told))
    }

    /// Nothing is left to do in it, whether or not the agent knows how it went.
    pub fn is_done(&self) -> bool {
        self.ended || self.is_finished()
    }

    /// When you, or your agent, last did something with it.
    pub(crate) fn used(&self) -> Option<SystemTime> {
        self.written.max(self.went)
    }
}

fn modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|file| file.modified()).ok()
}

impl Store {
    pub(crate) fn plans_folder(&self, project: &str) -> PathBuf {
        self.root().join(project).join(PLANS)
    }

    /// The plan's file, making sure it is one: these names come from the window.
    pub(crate) fn plan_file(&self, project: &str, name: &str) -> Result<PathBuf> {
        let file = self.plans_folder(project).join(format!("{name}.md"));
        if is_plain(project) && is_plain(name) && name != GUIDE && file.is_file() {
            Ok(file)
        } else {
            Err(Error::said("That plan isn't there any more."))
        }
    }

    /// Every plan, the newest first. A project's newest is the one being tested.
    pub fn plans(&self) -> Vec<ListedPlan> {
        let mut found: Vec<_> = folders(self.root())
            .into_iter()
            .flat_map(|(project, folder)| {
                let files = plan_files(&folder.join(PLANS));
                files.into_iter().map(move |file| (modified(&file), project.clone(), file))
            })
            .collect();
        found.sort_by(|a, b| b.cmp(a));
        found.into_iter().filter_map(|(at, project, file)| self.listed_plan(project, file, at)).collect()
    }

    fn listed_plan(&self, project: String, file: PathBuf, at: Option<SystemTime>) -> Option<ListedPlan> {
        let name = file.file_stem()?.to_str()?.to_string();
        let (mut plan, mut unreadable) = match fs::read_to_string(&file) {
            Ok(text) => (plan::read(&text), String::new()),
            Err(problem) => (Plan::default(), format!("The plan couldn't be read: {problem}")),
        };
        // One in the archive can have none left, if they've all moved to newer plans.
        if unreadable.is_empty() && plan.steps().next().is_none() && plan.newer.is_empty() {
            unreadable = "There are no steps in this plan.".into();
        }
        let kept = file.with_extension("json");
        let mut said = Answers::read(&kept).unwrap_or_default();
        let who = self.who(&project);
        let mut testers = Testers::of(&plan, &said, &who);
        if said.has_each() || testers == Testers::Everyone {
            testers = Testers::Everyone;
            said.turn_to(known(who.me));
        }
        let moved = said.follow(&plan, |id| self.note_of(&project, id));
        let each = (testers == Testers::Everyone).then(|| Each::others(self, &project, &plan, &said, &who));
        let keys: HashSet<_> = plan.steps().map(|step| step.key.clone()).collect();
        let (mut answers, mut before, mut noted) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
        for step in plan.sections.iter_mut().flat_map(|section| &mut section.steps) {
            step.was.extend(said.had(&step.key).filter(|key| !keys.contains(*key)).cloned());
            let (all, said) = (&said, said.steps.get(&step.key));
            // One that the agent wrote there is everyone's.
            let is_shared = each.is_some() && !step.note.is_empty();
            // The note you made there is the one it checks from then on.
            if step.note.is_empty() {
                step.note = said.map(|said| self.note_to_check(&project, step, said)).unwrap_or_default();
            }
            let note = self.note_of(&project, &step.note);
            let answer = if is_shared {
                stands_for(known(who.me), step, said, note.as_ref())
            } else {
                stands(step, said, note.as_ref())
            };
            let mut notes = all.noted_at(step, answer.is_some());
            notes.retain(|id| self.folder(&project, id).is_ok());
            if !notes.is_empty() {
                noted.insert(step.key.clone(), notes);
            }
            if let Some(answer) = answer {
                answers.insert(step.key.clone(), answer);
            } else if let Some(said) = said {
                before.insert(step.key.clone(), said.clone());
            }
        }
        // Something to test again, since you last did anything, comes before whatever you were at.
        let news = !before.is_empty() && at >= modified(&kept);
        let went = DateTime::parse_from_rfc3339(&said.went).ok().map(SystemTime::from);
        let begun = said.has_begun(&plan.version);
        let archived = !plan.newer.is_empty() && said.back != plan.newer;
        let (written, on, ended) = (at, std::mem::take(&mut said.on), said.ended.take());
        let part = part_of(&plan).or_else(|| part_in(&name));
        let at = at.map(|at| DateTime::<Local>::from(at).to_rfc3339()).unwrap_or_default();
        let mut listed = ListedPlan {
            shared: who.is_shared(),
            for_git: who.for_git(),
            held: who.on(&name).filter(|_| each.is_none()),
            testers,
            each,
            project,
            name,
            pictures: of_steps(&plan, &file, &said.pictures),
            checked: plan_compare::of_steps(&plan, &said.checked),
            run: of_plan(&plan, &file),
            file,
            at,
            plan,
            part,
            on,
            answers,
            before,
            noted,
            begun,
            ended: false,
            archived,
            unreadable,
            written,
            went,
            moved,
        };
        listed.ended = ended.is_some_and(|ended| is_over(&ended, &listed));
        let on = listed.step(&listed.on).filter(|step| !news && listed.is_needed(step)).map(|step| step.key.clone());
        listed.on = on.unwrap_or_else(|| if listed.ended { String::new() } else { listed.next("") });
        listed.compare(&said, &who);
        Some(listed)
    }

    /// The note a step checks, if it's there and can be read.
    pub(crate) fn note_of(&self, project: &str, id: &str) -> Option<Note> {
        self.folder(project, id).and_then(|folder| read_note(&folder)).ok()
    }

    pub fn plan(&self, project: &str, name: &str) -> Result<ListedPlan> {
        let file = self.plan_file(project, name)?;
        let at = modified(&file);
        self.listed_plan(project.to_string(), file, at).ok_or_else(|| Error::said("That plan isn't there any more."))
    }

    /// Keeps a plan you pasted. One for the same work as another takes its place, and the steps that are in both keep
    /// their answers.
    pub fn add_plan(&self, project: &str, text: &str, now: DateTime<Local>) -> Result<ListedPlan> {
        let new = plan::read(text);
        if new.steps().next().is_none() {
            return Err(Error::said("There are no steps in that. Paste a plan with a list in it."));
        }
        let project = folder_name(project);
        let old = self.replaced_by(&project, &new);
        self.put_plan(&project, text, &new, old, now)
    }

    /// Writes the plan, in the place of this old one if there is one.
    pub(crate) fn put_plan(
        &self,
        project: &str,
        text: &str,
        new: &Plan,
        old: Option<ListedPlan>,
        now: DateTime<Local>,
    ) -> Result<ListedPlan> {
        let folder = self.plans_folder(project);
        fs::create_dir_all(&folder)?;
        // The old plan still says which step an answer is for.
        old.as_ref().map_or(Ok(()), |old| self.settle(old))?;
        let is_new = old.is_none();
        let name = old.map_or_else(|| free_name(&folder, new, now), |old| old.name);
        {
            // It's written beside the answers, by way of a file with the same name as theirs.
            let _turn = self.turn_to_answer();
            if !is_new {
                self.keep_earlier(project, &name, new, now)?;
            }
            write_whole(&folder.join(format!("{name}.md")), text.as_bytes())?;
        }
        self.plan(project, &name)
    }

    /// To the Recycle Bin, with your answers.
    pub fn bin_plan(&self, project: &str, name: &str) -> Result<()> {
        let (file, printed) = (self.plan_file(project, name)?, self.printed_folder(project, name)?);
        let (earlier, pictures) = (self.earlier_folder(project, name)?, self.pictures_folder(project, name)?);
        bin(&file)?;
        // And what its commands printed, what you said before it changed, your pictures, and the films of a test run.
        let all = [file.with_extension("json"), printed, earlier, pictures, file.with_extension(RUN)];
        for kept in all.into_iter().filter(|kept| kept.exists()) {
            bin(&kept)?;
        }
        Ok(())
    }

    /// Puts how to write a plan beside the project's plans, and says where. An older version of Dogear may have
    /// written another one.
    pub fn plan_guide(&self, project: &str) -> Result<PathBuf> {
        let folder = self.plans_folder(&folder_name(project));
        write_guide(&folder)
    }

    /// Changes when any plan, an answer to one, or a test run does.
    pub fn plans_stamp(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        for (_, folder) in folders(self.root()) {
            for file in plan_files(&folder.join(PLANS)) {
                let (answers, run) = (file.with_extension("json"), file.with_extension(RUN).join(ABOUT));
                (modified(&file), modified(&answers), modified(&run), file).hash(&mut hasher);
            }
        }
        hasher.finish()
    }
}

/// `folder` is where the plans are.
fn write_guide(folder: &Path) -> Result<PathBuf> {
    let file = folder.join(format!("{GUIDE}.md"));
    if fs::read_to_string(&file).ok().as_deref() != Some(GUIDE_WORDS) {
        fs::create_dir_all(folder)?;
        write_whole(&file, GUIDE_WORDS.as_bytes())?;
    }
    Ok(file)
}

/// The same, from a note's folder: its note.md says where it is.
pub fn write_guide_beside(note: &Path) -> Result<PathBuf> {
    write_guide(&note.parent().unwrap_or(note).join(PLANS))
}

/// A plan for a branch is named after it, as an agent names it.
fn free_name(folder: &Path, plan: &Plan, now: DateTime<Local>) -> String {
    let is_free = |name: &String| !folder.join(format!("{name}.md")).exists();
    let branch = folder_name(&plan.branch.replace(['/', '\\'], "-"));
    if !plan.branch.is_empty() && is_free(&branch) {
        return branch;
    }
    let title = if plan.title.is_empty() { "Pasted" } else { &plan.title };
    let name = folder_name(&format!("{} {title}", now.format("%Y-%m-%d %H%M%S")));
    // An agent can send several at once.
    let numbered = (2..).map(|number| format!("{name} {number}"));
    [name.clone()].into_iter().chain(numbered).find(is_free).unwrap_or(name)
}

fn plan_files(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder) else { return Vec::new() };
    let is_plan = |file: &PathBuf| {
        let ending = file.extension().is_some_and(|ending| ending.eq_ignore_ascii_case("md"));
        ending && file.is_file() && file.file_stem().is_some_and(|name| name != GUIDE)
    };
    entries.flatten().map(|entry| entry.path()).filter(is_plan).collect()
}

#[cfg(test)]
#[path = "plans_tests.rs"]
mod tests;
