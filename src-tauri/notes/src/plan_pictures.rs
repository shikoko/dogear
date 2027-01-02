//! The pictures you add to a step of a test plan while you test, without making a note. The files are in
//! `plans/<name>.pictures`. Your answers say which step each belongs to, and what you did last before it, so that the frame
//! rate with the rain and without it can be told apart.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local, TimeDelta};
use serde::{Deserialize, Deserializer, Serialize};

use crate::error::{Error, Result};
use crate::mcp::cloud::small_name;
use crate::names::is_plain;
use crate::note::{nobody, performance, person};
use crate::performance::Performance;
use crate::plan::{Plan, Step};
use crate::plan_answers::Answers;
use crate::plans::ListedPlan;
use crate::recycle::bin;
use crate::runs::was_at;
use crate::store::{Store, write_whole};
use crate::who::Who;

/// What the folder's name ends in, after the plan's.
pub(crate) const PICTURES: &str = "pictures";

/// How long a picture is in the cloud copy. They're big, and a plan stays there for good.
const IN_THE_CLOUD: TimeDelta = TimeDelta::days(30);

/// What there is to know about a picture.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shot {
    /// The key of the step.
    pub step: String,
    /// The number of what it was taken after, among the commands, places and pictures of the step. 0 if you did nothing yet.
    pub after: usize,
    /// If that's a command or a place, what it was.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub did: String,
    /// What it's of, in the plan's words: "Make it rain".
    #[serde(skip_serializing_if = "String::is_empty")]
    pub words: String,
    /// Why the step had to be tested again then. If it says something else now, this is of an older build.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub again: String,
    /// Who took it, by their number in a shared project (who.rs), and when.
    #[serde(skip_serializing_if = "nobody", deserialize_with = "person")]
    pub by: u32,
    pub at: String,
    /// How fast the app ran then, if it said so.
    #[serde(skip_serializing_if = "Performance::is_empty", deserialize_with = "performance")]
    pub performance: Performance,
}

/// A picture of a step, and where it is.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Picture {
    pub name: String,
    pub file: PathBuf,
    /// The same picture, smaller. It's the full-size one where there's no other.
    pub small: PathBuf,
    #[serde(flatten)]
    pub shot: Shot,
}

impl Shot {
    /// It's of this step, as it's tested now.
    fn is_of(&self, step: &Step) -> bool {
        was_at(&self.step, step) && (step.again.is_empty() || self.again == step.again)
    }
}

impl Picture {
    /// Which one it is, and where: `Picture "Make it rain", after `weather rain`: C:\…`. Then how fast the app ran, if it
    /// told Dogear.
    fn in_words(&self, who: &Who) -> String {
        let shot = &self.shot;
        let words = if shot.words.is_empty() { String::new() } else { format!(" \"{}\"", shot.words) };
        let after = if shot.did.is_empty() { String::new() } else { format!(", after `{}`", shot.did) };
        let by = who.other(shot.by).map(|name| format!(", by {name}")).unwrap_or_default();
        let speed = shot.performance.in_words();
        let speed = if speed.is_empty() { speed } else { format!("\nHow fast the app ran: {speed}.") };
        format!("Picture{words}{after}{by}: {}{speed}", self.file.display())
    }
}

/// The pictures of each step, by its key, the first one first. `file` is the plan's.
pub(crate) fn of_steps(plan: &Plan, file: &Path, shots: &BTreeMap<String, Shot>) -> BTreeMap<String, Vec<Picture>> {
    if shots.is_empty() {
        return BTreeMap::new();
    }
    let folder = file.with_extension(PICTURES);
    let picture = |(name, shot): (&String, &Shot)| {
        let (file, small) = (folder.join(name), folder.join(small_name(name)));
        let small = if small.is_file() { small } else { file.clone() };
        Picture { name: name.clone(), file, small, shot: shot.clone() }
    };
    let of = |step: &Step| shots.iter().filter(|(_, shot)| shot.is_of(step)).map(picture).collect::<Vec<_>>();
    plan.steps().map(|step| (step.key.clone(), of(step))).filter(|(_, pictures)| !pictures.is_empty()).collect()
}

/// Only the ones with a name that can't lead out of the plan's folder. In a shared project others write the answers too.
pub(crate) fn in_their_folder<'de, D>(from: D) -> std::result::Result<BTreeMap<String, Shot>, D::Error>
where
    D: Deserializer<'de>,
{
    let mut shots = BTreeMap::<String, Shot>::deserialize(from)?;
    shots.retain(|name, _| is_plain(name));
    Ok(shots)
}

impl Answers {
    /// Takes out the pictures of these steps, each with the step's key in the plan it goes to.
    pub(crate) fn take_pictures(&mut self, steps: &[(Step, String)]) -> BTreeMap<String, Shot> {
        let to = |shot: &Shot| steps.iter().find(|(step, _)| was_at(&shot.step, step)).map(|(_, key)| key.clone());
        let gone: Vec<_> = self.pictures.extract_if(.., |_, shot| to(shot).is_some()).collect();
        gone.into_iter().map(|(name, shot)| (name, Shot { step: to(&shot).unwrap_or_default(), ..shot })).collect()
    }
}

impl Store {
    pub(crate) fn pictures_folder(&self, project: &str, name: &str) -> Result<PathBuf> {
        Ok(self.plan_file(project, name)?.with_extension(PICTURES))
    }

    /// Keeps a picture at a step, which is where you are now. `shot` says what it's of. `small` is the same one, made
    /// smaller.
    pub fn add_picture(
        &self,
        project: &str,
        name: &str,
        shot: Shot,
        (png, small): (&[u8], Option<&[u8]>),
        now: DateTime<Local>,
    ) -> Result<()> {
        let plan = self.plan(project, name)?;
        let step = plan.step(&shot.step).ok_or_else(|| Error::said("That step isn't in the plan any more."))?;
        let folder = self.pictures_folder(project, name)?;
        fs::create_dir_all(&folder)?;
        let file = format!("{}.png", now.format("%Y-%m-%d-%H%M%S-%3f"));
        write_whole(&folder.join(&file), png)?;
        // Without it, the full-size one is shown.
        let _ = small.map(|small| write_whole(&folder.join(small_name(&file)), small));
        let (key, again, by) = (step.key.clone(), step.again.clone(), self.who(project).me);
        let shot = Shot { step: key.clone(), again, by, at: now.to_rfc3339(), ..shot };
        self.change_answers(&plan, |answers| {
            answers.pictures.insert(file, shot);
            answers.go_to(key);
            answers.begin(&plan.plan.version);
        })
    }

    /// To the Recycle Bin. If that fails, the step keeps it.
    pub fn delete_picture(&self, project: &str, name: &str, picture: &str) -> Result<()> {
        let plan = self.plan(project, name)?;
        let Some(found) = plan.pictures.values().flatten().find(|it| it.name == picture) else { return Ok(()) };
        if found.file.is_file() {
            bin(&found.file)?;
        }
        self.change_answers(&plan, |answers| drop(answers.pictures.remove(picture)))?;
        let _ = fs::remove_file(self.pictures_folder(project, name)?.join(small_name(picture)));
        Ok(())
    }

    /// How a step's commands went, what the app said to its checks and which pictures you took there, by the step's key. Only
    /// for steps with one of those.
    pub(crate) fn did_in_words(&self, plan: &ListedPlan) -> BTreeMap<String, String> {
        let mut words = self.runs_in_words(plan);
        let who = self.who(&plan.project);
        for step in plan.plan.steps().filter(|step| step.is_first()) {
            let pictures = plan.pictures.get(&step.key).into_iter().flatten().map(|it| it.in_words(&who));
            let checked = plan.checked.get(&step.key).into_iter().flatten().map(|it| it.in_words(&who));
            for one in checked.chain(pictures) {
                let all = words.entry(step.key.clone()).or_default();
                if !all.is_empty() {
                    all.push('\n');
                }
                all.push_str(&one);
            }
        }
        words
    }

    /// Copies these pictures to the plan that their steps moved to.
    pub(crate) fn copy_pictures(
        &self,
        from: &ListedPlan,
        to: &ListedPlan,
        names: &BTreeMap<String, Shot>,
    ) -> Result<()> {
        let [old, new] = [from, to].map(|plan| plan.file.with_extension(PICTURES));
        for name in names.keys().flat_map(|name| [name.clone(), small_name(name)]) {
            // The cloud copy has none of them.
            if old.join(&name).is_file() {
                fs::create_dir_all(&new)?;
                fs::copy(old.join(&name), new.join(&name))?;
            }
        }
        Ok(())
    }

    /// Where a plan's pictures are, and the names of the ones for the cloud copy.
    pub fn pictures_to_send(&self, plan: &ListedPlan) -> Result<(PathBuf, Vec<String>)> {
        let since = Local::now() - IN_THE_CLOUD;
        let is_new = |shot: &Shot| DateTime::parse_from_rfc3339(&shot.at).is_ok_and(|at| at > since);
        let shots = self.given(plan)?.pictures.into_iter();
        let names = shots.filter(|(_, shot)| is_new(shot)).map(|(name, _)| name).collect();
        Ok((plan.file.with_extension(PICTURES), names))
    }

    /// The pictures that these answers name and that aren't with the plan, if they're with another one here. An AI moved
    /// their steps in the cloud copy, where the files themselves can't be moved.
    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn find_pictures(&self, project: &str, name: &str, answers: &Answers) -> Result<()> {
        let plans = self.plans_folder(project);
        let folder = plans.join(format!("{name}.{PICTURES}"));
        for file in answers.pictures.keys().filter(|file| !folder.join(file).exists()) {
            let beside = fs::read_dir(&plans)?.flatten().map(|entry| entry.path());
            let mut others = beside.filter(|other| other.extension().is_some_and(|ending| ending == PICTURES));
            if let Some(other) = others.find(|other| other.join(file).is_file()) {
                fs::create_dir_all(&folder)?;
                fs::copy(other.join(file), folder.join(file))?;
            }
        }
        Ok(())
    }

    /// Takes them out of the plan they were in.
    pub(crate) fn drop_pictures(&self, from: &ListedPlan, names: &BTreeMap<String, Shot>) {
        let folder = from.file.with_extension(PICTURES);
        for name in names.keys() {
            let _ = fs::remove_file(folder.join(name));
            let _ = fs::remove_file(folder.join(small_name(name)));
        }
    }
}

#[cfg(test)]
#[path = "plan_pictures_tests.rs"]
mod tests;
