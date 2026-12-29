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
use crate::note::{Note, Status};
use crate::plan::{self, Plan, Step};
use crate::plan_answers::{Answer, Answers, Verdict, answer_of, is_same, stands};
use crate::plan_end::is_over;
use crate::plan_order::{Part, part_in, part_of};
use crate::recycle::bin;
use crate::store::{Listed, Store, folder_name, folders, is_plain, read as read_note, write_whole};
use crate::who::Held;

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
    /// Who is on it, if somebody started it.
    pub held: Option<Held>,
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

    /// There's something left to do, or to tell the agent.
    pub fn is_live(&self) -> bool {
        !self.archived
            && !self.ended
            && self.steps().any(|step| self.answers.get(&step.key).is_none_or(|answer| !answer.told))
    }

    /// Nothing is left to do in it, whether or not the agent knows how it went.
    pub fn is_done(&self) -> bool {
        self.ended || self.steps().all(|step| self.answers.contains_key(&step.key))
    }

    /// When you, or your agent, last did something with it.
    pub(crate) fn used(&self) -> Option<SystemTime> {
        self.written.max(self.went)
    }
}

/// Where what's wrong at a step was written down.
pub enum Wrong {
    New(Box<Listed>),
    /// The id of the note the step checks.
    SentBack(String),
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
        let moved = said.follow(&plan, |id| self.note_of(&project, id));
        let keys: HashSet<_> = plan.steps().map(|step| step.key.clone()).collect();
        let (mut answers, mut before) = (BTreeMap::new(), BTreeMap::new());
        for step in plan.sections.iter_mut().flat_map(|section| &mut section.steps) {
            step.was.extend(said.had(&step.key).filter(|key| !keys.contains(*key)).cloned());
            let said = said.steps.get(&step.key);
            // The note you made there is the one it checks from then on.
            if step.note.is_empty() {
                step.note = said.map(|said| said.note.clone()).unwrap_or_default();
            }
            let note = self.note_of(&project, &step.note);
            if let Some(answer) = stands(step, said, note.as_ref()) {
                answers.insert(step.key.clone(), answer);
            } else if let Some(said) = said {
                before.insert(step.key.clone(), said.clone());
            }
        }
        // Something to test again, since you last did anything, comes before whatever you were at.
        let news = !before.is_empty() && at >= modified(&kept);
        let went = DateTime::parse_from_rfc3339(&said.went).ok().map(SystemTime::from);
        let begun = said.has_begun(&plan.version);
        let (written, on, ended) = (at, said.on, said.ended);
        let archived = !plan.newer.is_empty() && said.back != plan.newer;
        let part = part_of(&plan).or_else(|| part_in(&name));
        let at = at.map(|at| DateTime::<Local>::from(at).to_rfc3339()).unwrap_or_default();
        let who = self.who(&project);
        let mut listed = ListedPlan {
            shared: who.is_shared(),
            held: who.on(&name),
            project,
            name,
            file,
            at,
            plan,
            part,
            on,
            answers,
            before,
            begun,
            ended: false,
            archived,
            unreadable,
            written,
            went,
            moved,
        };
        listed.ended = ended.is_some_and(|ended| is_over(&ended, &listed));
        let on = listed.step(&listed.on).filter(|step| !news && listed.counts(step)).map(|step| step.key.clone());
        listed.on = on.unwrap_or_else(|| if listed.ended { String::new() } else { listed.next("") });
        Some(listed)
    }

    /// The note a step checks, if it's there and can be read.
    fn note_of(&self, project: &str, id: &str) -> Option<Note> {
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
        let folder = self.plans_folder(&project);
        fs::create_dir_all(&folder)?;
        let old = self.replaced_by(&project, &new);
        // The old plan still says which step an answer is for.
        old.as_ref().map_or(Ok(()), |old| self.settle(old))?;
        let is_new = old.is_none();
        let name = old.map_or_else(|| free_name(&folder, &new, now), |old| old.name);
        {
            // It's written beside the answers, by way of a file with the same name as theirs.
            let _turn = self.turn_to_answer();
            if !is_new {
                self.keep_earlier(&project, &name, &new, now)?;
            }
            write_whole(&folder.join(format!("{name}.md")), text.as_bytes())?;
        }
        self.plan(&project, &name)
    }

    /// Writes down which step each answer is for now, if the agent wrote one in another way.
    pub(crate) fn settle(&self, plan: &ListedPlan) -> Result<()> {
        if plan.moved { self.change_answers(plan, |_| ()) } else { Ok(()) }
    }

    /// Changes your answers to a plan, and gives it as it is after.
    pub(crate) fn change_answers(&self, plan: &ListedPlan, change: impl FnOnce(&mut Answers)) -> Result<()> {
        let _turn = self.turn_to_answer();
        self.write_answers(plan, change)
    }

    /// The same, for whoever has the turn already.
    pub(crate) fn write_answers(&self, plan: &ListedPlan, change: impl FnOnce(&mut Answers)) -> Result<()> {
        let mut answers = self.given(plan)?;
        if !plan.ended {
            answers.ended = None;
        }
        change(&mut answers);
        write_whole(&plan.file.with_extension("json"), &serde_json::to_vec_pretty(&answers)?)
    }

    /// Your answers as they're kept, each under the key that its step has now.
    pub(crate) fn given(&self, plan: &ListedPlan) -> Result<Answers> {
        let kept = plan.file.with_extension("json");
        // A file that's there and can't be read is never written over.
        let mut answers = if kept.exists() { Answers::read(&kept)? } else { Answers::default() };
        answers.follow(&plan.plan, |id| self.note_of(&plan.project, id));
        Ok(answers)
    }

    /// Your answers, with the ones you gave by answering a note: whoever reads them may not have that note.
    pub fn answers_as_given(&self, plan: &ListedPlan) -> Option<String> {
        let mut answers = Answers::read(&plan.file.with_extension("json")).unwrap_or_default();
        answers.follow(&plan.plan, |id| self.note_of(&plan.project, id));
        answers.steps.extend(plan.answers.clone());
        (answers != Answers::default()).then(|| serde_json::to_string(&answers).ok()).flatten()
    }

    /// Goes to a step. Empty for the page about the plan, the first step that's left, or the end.
    pub fn go_to_step(&self, project: &str, name: &str, key: &str) -> Result<()> {
        let plan = self.plan(project, name)?;
        self.change_answers(&plan, |answers| {
            answers.go_to(key.to_string());
            if !key.is_empty() {
                answers.begin(&plan.plan.version);
            }
        })
    }

    /// Answers a step, or takes the answer back, and goes on to the next one if `go_on`. If the step checks a note that
    /// waits for your answer, it's the note's answer too.
    pub fn answer_step(
        &self,
        project: &str,
        name: &str,
        key: &str,
        answer: Option<(Verdict, &str)>,
        go_on: bool,
    ) -> Result<()> {
        self.answer(project, name, key, answer.map(|(verdict, text)| (verdict, text, "")), go_on)
    }

    /// The same, with the note that was just made there, if there is one.
    fn answer(
        &self,
        project: &str,
        name: &str,
        key: &str,
        answer: Option<(Verdict, &str, &str)>,
        go_on: bool,
    ) -> Result<()> {
        let mut plan = self.plan(project, name)?;
        let step = plan.step(key).cloned().ok_or_else(|| Error::said("That step isn't in the plan any more."))?;
        let key = step.key.as_str();
        // Before the note it checks changes, because an answer can be found by its note.
        self.settle(&plan)?;
        if self.folder(project, &step.note).is_ok() {
            self.answer_note(project, &step.note, answer.map(|(verdict, text, _)| (verdict, text)))?;
        }
        let test_again = plan.before.contains_key(key);
        // Only which step is next depends on this one.
        match answer {
            Some((verdict, text, _)) => {
                plan.answers.insert(key.to_string(), Answer { verdict, text: text.into(), ..Answer::default() });
            }
            None => drop(plan.answers.remove(key)),
        }
        self.change_answers(&plan, |answers| {
            let on = if go_on { plan.next(key) } else { answers.on.clone() };
            answers.go_to(on);
            answers.begin(&plan.plan.version);
            let mut last = answers.steps.remove(key).unwrap_or_default();
            let mut before = std::mem::take(&mut last.before);
            let new = answer.map(|(verdict, text, note)| {
                let note = if note.is_empty() { last.note.clone() } else { note.to_string() };
                if test_again {
                    before.push(last);
                }
                let (text, version) = (text.trim().to_string(), plan.plan.version.clone());
                let before = std::mem::take(&mut before);
                Answer { verdict, text, note, again: step.again.clone(), version, before, ..Answer::default() }
            });
            // Taken back, it says again what you said the time before, and the step is as open as it was.
            let new = new.or_else(|| before.pop().map(|last| Answer { before, ..last }));
            new.map(|new| answers.steps.insert(key.to_string(), new));
        })
    }

    /// The same answer for several notes of a step, or only for the step itself. The plan goes on after the last one.
    pub fn answer_steps(
        &self,
        project: &str,
        name: &str,
        keys: &[String],
        answer: Option<(Verdict, &str)>,
        go_on: bool,
    ) -> Result<()> {
        let last = keys.len().saturating_sub(1);
        keys.iter()
            .enumerate()
            .try_for_each(|(at, key)| self.answer_step(project, name, key, answer, go_on && at == last))
    }

    fn answer_note(&self, project: &str, id: &str, answer: Option<(Verdict, &str)>) -> Result<()> {
        let note = read_note(&self.folder(project, id)?)?;
        let answered = answer_of(&note);
        let same = answer.zip(answered).is_some_and(|((verdict, text), it)| is_same((verdict, text.trim()), it));
        // One that's with Claude, or that Claude never had, isn't waiting for an answer.
        if same || (answered.is_none() && note.status != Status::Check) {
            return Ok(());
        }
        if answered.is_some() {
            self.check_again(project, id)?;
        }
        match answer {
            Some((Verdict::Done, _)) => self.close(project, id),
            Some((Verdict::Wrong, text)) => self.send_back(project, id, text.trim()),
            Some((Verdict::Skipped, _)) | None => Ok(()),
        }
    }

    /// The note this step checks, if it can be sent back with what's wrong now.
    pub fn note_to_send_back(&self, project: &str, step: &Step) -> Option<String> {
        let note = self.note_of(project, &step.note)?;
        (note.status == Status::Check || answer_of(&note).is_some()).then(|| step.note.clone())
    }

    /// Says what's wrong at a step. If the step checks a note, that one is sent back and its id returned. If not, this is
    /// a new note.
    pub fn wrong_at(&self, project: &str, name: &str, key: &str, note: &Note, now: DateTime<Local>) -> Result<Wrong> {
        let plan = self.plan(project, name)?;
        let step = plan.step(key).ok_or_else(|| Error::said("That step isn't in the plan any more."))?;
        if let Some(id) = self.note_to_send_back(project, step) {
            self.answer_step(project, name, key, Some((Verdict::Wrong, &note.text)), true)?;
            if note.saving {
                // What you said is there, whether this works or not.
                let _ = self.change(project, &id, |it| it.saving = true);
            }
            return Ok(Wrong::SentBack(id));
        }
        let note = Note { plan: name.to_string(), step: step.key.clone(), ..note.clone() };
        let made = self.create(project, &note, now)?;
        // The words are safe in the note, which also says which step they're about.
        let _ = self.answer(project, name, key, Some((Verdict::Wrong, &note.text, &made.id)), true);
        Ok(Wrong::New(Box::new(made)))
    }

    /// The results were copied for the agent, with these notes, which are Claude's from now on.
    pub fn told_results(&self, project: &str, name: &str, notes: &[String]) -> Result<()> {
        for id in notes {
            self.give(project, id)?;
        }
        let plan = self.plan(project, name)?;
        self.change_answers(&plan, |answers| {
            // The ones you gave by answering a note are written down now, too.
            answers.steps.extend(plan.answers.clone());
            answers.steps.values_mut().for_each(|answer| answer.told = true);
        })
    }

    /// To the Recycle Bin, with your answers.
    pub fn bin_plan(&self, project: &str, name: &str) -> Result<()> {
        let (file, printed) = (self.plan_file(project, name)?, self.printed_folder(project, name)?);
        let earlier = self.earlier_folder(project, name)?;
        bin(&file)?;
        // And what its commands printed, and what you said before it changed.
        for kept in [file.with_extension("json"), printed, earlier].into_iter().filter(|kept| kept.exists()) {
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

    /// Changes when any plan, or an answer to one, does.
    pub fn plans_stamp(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        for (_, folder) in folders(self.root()) {
            for file in plan_files(&folder.join(PLANS)) {
                let answers = file.with_extension("json");
                (modified(&file), modified(&answers), file).hash(&mut hasher);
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
