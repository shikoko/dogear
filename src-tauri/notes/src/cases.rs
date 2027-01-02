//! A project's test cases on disk: what has to work in every version of its app. An AI writes each as `cases/<name>.md` in the
//! project's folder, and what Dogear knows about it is beside it in `cases/<name>.json`. One is never used up: it's tested
//! again and again (case_sets.rs), and how it went each time is kept for good (case_results.rs).

use std::collections::BTreeSet;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::case_form::{About, Case, labelled, read};
use crate::case_labels::CaseLabels;
#[cfg(not(target_family = "wasm"))]
use crate::case_results::by_when;
use crate::case_results::{State, Tested, Worked};
use crate::error::{Error, Result};
use crate::plan::Step;
use crate::recycle::bin;
use crate::store::{Store, folder_name, folders, is_plain, write_whole};
#[cfg(not(target_family = "wasm"))]
use crate::who::known;
use crate::wiki_links::{page_name, wrong_name};

/// In the project's folder, beside the notes.
pub(crate) const FOLDER: &str = "cases";
const GONE: &str = "That test case isn't there any more.";

/// What Dogear knows about a test case.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Kept {
    /// When its text came last, with the time zone.
    pub at: String,
    /// The labels that you chose yourself. An AI can't change them.
    #[serde(skip_serializing_if = "CaseLabels::is_empty")]
    pub yours: CaseLabels,
    /// It has to be tested again, whatever the last result says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub again: Option<Again>,
    /// Every time it was tested, the oldest first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub results: Vec<Tested>,
    /// When an AI took it out. Empty if it's in use.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub archived: String,
    /// Anything else in the file, by a later Dogear, is left as it is.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Again {
    pub why: String,
    pub at: String,
}

/// A test case, where it is and how it stands.
#[derive(Clone, Debug, Default, Serialize)]
pub struct ListedCase {
    pub project: String,
    pub name: String,
    pub title: String,
    #[serde(flatten)]
    pub about: About,
    /// What's over its steps.
    pub text: String,
    pub steps: Vec<Step>,
    pub state: State,
    /// Why it has to be tested again.
    pub why: String,
    /// You or an AI said so. Otherwise it's because what was wrong is fixed.
    pub marked: bool,
    pub worked: Option<Worked>,
    /// The newest first.
    pub results: Vec<Tested>,
    /// Which labels you chose yourself.
    pub yours: Vec<&'static str>,
    pub archived: bool,
    /// Why there's nothing in it, if a file can't be read.
    pub unreadable: String,
}

/// Nothing if it isn't there. One that can't be read is never written over, as nothing else has the history.
pub(crate) fn kept(file: &Path) -> Result<Kept> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(problem) if problem.kind() == ErrorKind::NotFound => return Ok(Kept::default()),
        Err(problem) => return Err(problem.into()),
    };
    serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|problem| Error::said(format!("{} couldn't be read: {problem}", file.display())))
}

impl Store {
    pub(crate) fn cases_folder(&self, project: &str) -> PathBuf {
        self.root().join(project).join(FOLDER)
    }

    /// Its file, making sure it is one: these names come from the window, and from an AI.
    pub(crate) fn case_file(&self, project: &str, name: &str) -> Result<PathBuf> {
        let file = self.cases_folder(project).join(format!("{name}.md"));
        if is_plain(project) && wrong_name(name).is_none() && file.is_file() {
            Ok(file)
        } else {
            Err(Error::said(GONE))
        }
    }

    /// Every test case of every project, by their titles. The ones in the archive too.
    pub fn cases(&self) -> Vec<ListedCase> {
        folders(self.root()).into_iter().flat_map(|(project, _)| self.cases_of(&project)).collect()
    }

    /// The same, of one project.
    pub fn cases_of(&self, project: &str) -> Vec<ListedCase> {
        let folder = self.cases_folder(project);
        let mut cases: Vec<_> =
            case_files(&folder).iter().filter_map(|name| self.listed_case(project, &folder, name)).collect();
        cases.sort_by_cached_key(|it| (it.title.to_lowercase(), it.name.clone()));
        cases
    }

    pub fn case(&self, project: &str, name: &str) -> Result<ListedCase> {
        self.case_file(project, name)?;
        self.listed_case(project, &self.cases_folder(project), name).ok_or_else(|| Error::said(GONE))
    }

    /// Its text as it was sent, with its labels as they are now.
    pub fn case_text(&self, project: &str, name: &str) -> Result<String> {
        let file = self.case_file(project, name)?;
        let text = fs::read_to_string(&file)?;
        let yours = kept(&file.with_extension("json"))?.yours;
        Ok(if yours.is_empty() { text } else { labelled(&text, &yours.over(read(&text).about)) })
    }

    /// None if there's no such test case.
    fn listed_case(&self, project: &str, folder: &Path, name: &str) -> Option<ListedCase> {
        let file = folder.join(format!("{name}.md"));
        let (case, mut unreadable) = match fs::read_to_string(&file) {
            Ok(text) => (read(&text), String::new()),
            Err(problem) if problem.kind() == ErrorKind::NotFound => return None,
            Err(problem) => (Case::default(), format!("The test case couldn't be read: {problem}")),
        };
        let kept = kept(&file.with_extension("json")).unwrap_or_else(|problem| {
            unreadable = problem.to_string();
            Kept::default()
        });
        let (state, why) = kept.stands(|id| self.note_of(project, id).map(|note| note.status));
        Some(ListedCase {
            project: project.into(),
            // Its file says what it's called, as someone can have changed what's in it.
            name: page_name(name),
            title: if case.title.is_empty() { name.into() } else { case.title },
            about: kept.yours.over(case.about),
            text: case.text,
            steps: case.steps,
            state,
            why,
            marked: kept.asked_again().is_some(),
            worked: kept.worked(),
            yours: kept.yours.names(),
            results: kept.results.into_iter().rev().collect(),
            archived: !kept.archived.is_empty(),
            unreadable,
        })
    }

    /// Saves a test case. One with the same name is replaced, and comes out of the archive. Its history stays, and so do the
    /// labels you chose. `first` is how its steps went before they were one. True if there was none with this name.
    pub fn put_case(&self, project: &str, text: &str, first: Option<Tested>, at: DateTime<Local>) -> Result<bool> {
        let project = folder_name(project);
        let case = read(text);
        if let Some(wrong) = wrong_name(&case.name) {
            return Err(Error::said(wrong));
        }
        let is_new = {
            let _turn = self.turn_to_answer();
            let folder = self.cases_folder(&project);
            let file = folder.join(format!("{}.md", case.name));
            let about = file.with_extension("json");
            let mut now = kept(&about)?;
            (now.at, now.archived) = (at.to_rfc3339(), String::new());
            // The same can come again, if the cloud copy didn't hear that it was done.
            now.results.extend(first.filter(|first| now.results.iter().all(|it| it.plan != first.plan)));
            let is_new = !file.exists();
            fs::create_dir_all(&folder)?;
            write_whole(&about, &serde_json::to_vec_pretty(&now)?)?;
            write_whole(&file, text.as_bytes())?;
            is_new
        };
        self.renew_sets(&project, &case.name, at)?;
        Ok(is_new)
    }

    /// Changes what's known about a test case, if it's anything else after. Whoever calls this has the turn to answer.
    pub(crate) fn change_kept(
        &self,
        project: &str,
        name: &str,
        change: impl FnOnce(&mut Kept) -> bool,
    ) -> Result<bool> {
        let about = self.case_file(project, name)?.with_extension("json");
        let mut now = kept(&about)?;
        let is_other = change(&mut now);
        if is_other {
            write_whole(&about, &serde_json::to_vec_pretty(&now)?)?;
        }
        Ok(is_other)
    }

    /// Says that it has to be tested again. Without a reason, that it hasn't any more.
    pub fn test_case_again(&self, project: &str, name: &str, why: &str, at: DateTime<Local>) -> Result<()> {
        let why = why.split_whitespace().collect::<Vec<_>>().join(" ");
        let again = (!why.is_empty()).then(|| Again { why, at: at.to_rfc3339() });
        let _turn = self.turn_to_answer();
        self.change_kept(project, name, |kept| {
            let is_other = kept.again.as_ref().map(|it| &it.why) != again.as_ref().map(|it| &it.why)
                || kept.again.is_some() && kept.results.last().is_some();
            kept.again = again;
            is_other
        })
        .map(drop)
    }

    /// Takes a test case out of use, or puts it back. Nothing of it is deleted.
    pub fn archive_case(&self, project: &str, name: &str, at: Option<DateTime<Local>>) -> Result<()> {
        let _turn = self.turn_to_answer();
        let archived = at.map(|at| at.to_rfc3339()).unwrap_or_default();
        self.change_kept(project, name, |kept| {
            kept.archived = archived;
            true
        })
        .map(drop)
    }

    /// To the Recycle Bin, with its history.
    pub fn bin_case(&self, project: &str, name: &str) -> Result<()> {
        let _turn = self.turn_to_answer();
        let file = self.case_file(project, name)?;
        let about = file.with_extension("json");
        bin(&file)?;
        if about.exists() { bin(&about) } else { Ok(()) }
    }

    /// The names of a project's test cases that are in use.
    pub fn case_names(&self, project: &str) -> BTreeSet<String> {
        self.cases_of(project).into_iter().filter(|it| !it.archived).map(|it| it.name).collect()
    }

    pub(crate) fn hash_cases(&self, hasher: &mut impl Hasher) {
        for (_, project) in folders(self.root()) {
            let files = fs::read_dir(project.join(FOLDER)).into_iter().flatten().flatten();
            let changed = |file: fs::DirEntry| (file.path(), file.metadata().and_then(|about| about.modified()).ok());
            let mut files: Vec<(PathBuf, Option<SystemTime>)> = files.map(changed).collect();
            files.sort();
            files.hash(hasher);
        }
    }
}

/// What two PCs know about a test case, once it's one again: every time that either tested it, and the rest as one of them
/// changed it. `before` is how both had it.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn both(before: &str, here: &str, there: &str) -> Result<String> {
    let read = serde_json::from_str::<Kept>;
    let (before, here, mut both) = (read(before)?, read(here)?, read(there)?);
    let is_same = |one: &Tested, other: &Tested| {
        (&one.plan, one.turn, known(one.by)) == (&other.plan, other.turn, known(other.by))
    };
    for mine in here.results {
        match both.results.iter_mut().find(|it| is_same(it, &mine)) {
            // Somebody changed what they said then.
            Some(its) if by_when(&mine.at, &its.at).is_gt() => *its = mine,
            Some(_) => {}
            // You took it back there.
            None if before.results.contains(&mine) => {}
            None => both.results.push(mine),
        }
    }
    both.results.sort_by(|one, other| by_when(&one.at, &other.at));
    if here.again != before.again {
        let is_newer =
            both.again.as_ref().zip(here.again.as_ref()).is_none_or(|(its, mine)| by_when(&mine.at, &its.at).is_gt());
        if both.again == before.again || is_newer {
            both.again = here.again;
        }
    }
    if here.yours != before.yours {
        both.yours = here.yours.and(both.yours);
    }
    if both.archived == before.archived {
        both.archived = here.archived;
    }
    Ok(serde_json::to_string_pretty(&both)?)
}

/// The names of the test cases in this folder.
fn case_files(folder: &Path) -> Vec<String> {
    let files = fs::read_dir(folder).into_iter().flatten().flatten();
    let names = files.filter_map(|file| file.file_name().into_string().ok());
    let mut names: Vec<_> = names.filter_map(|name| Some(name.strip_suffix(".md")?.to_string())).collect();
    names.retain(|name| wrong_name(name).is_none());
    names
}

#[cfg(test)]
#[path = "cases_tests.rs"]
mod tests;
