//! How a shared project was when this PC last had the same as the cloud copy. What's different from it here was changed
//! here, and what has a higher number there was changed there. It's in `.shared`, beside the projects' folders.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use dogear_notes::done::stand_in;
use dogear_notes::error::Error;
use dogear_notes::shared::place::Place;
use dogear_notes::store::write_whole;
use serde::{Deserialize, Serialize};

use crate::Result;

/// The dot keeps it from being taken for a project.
const FOLDER: &str = ".shared";
const FILE: &str = "seen.json";
/// The words as both sides had them last.
const WORDS: &str = "words";
/// Where files come first, before they're put in their place.
const COMING: &str = "coming";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct One {
    /// The last change of it that's known here.
    pub number: u64,
    /// It isn't there any more.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub gone: bool,
    /// Of what's here, when that was the same as there. Empty for a file that hasn't come yet.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub stamp: String,
    /// How big it is there. 0 for words.
    #[serde(skip_serializing_if = "is_zero")]
    pub size: u64,
}

impl One {
    /// What's there couldn't be taken yet, so whatever is here is older.
    pub fn has_to_come(&self) -> bool {
        !self.gone && self.stamp.is_empty()
    }
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde gives a reference")]
fn is_zero(size: &u64) -> bool {
    *size == 0
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Seen {
    /// Everything there up to this number is done here.
    pub number: u64,
    /// By the path in the project's folder.
    pub files: BTreeMap<String, One>,
    /// The version of Dogear that didn't understand some of it. A newer one looks at everything again.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub puzzled: String,
    /// Files that were here in another way when one came from there.
    #[serde(skip)]
    pub own: HashSet<String>,
    #[serde(skip)]
    folder: PathBuf,
}

impl Seen {
    /// `project` is the name of its folder here. Without that folder there's nothing here to compare, so everything comes
    /// again, instead of being deleted for everyone.
    pub fn open(root: &Path, project: &str, version: &str) -> Self {
        let folder = root.join(FOLDER).join(project);
        let text = fs::read_to_string(folder.join(FILE)).unwrap_or_default();
        let mut seen: Self = serde_json::from_str(&text).unwrap_or_default();
        if !root.join(project).is_dir() {
            seen = Self::default();
        } else if !seen.puzzled.is_empty() && seen.puzzled != version {
            seen.number = 0;
            seen.puzzled.clear();
            seen.files.retain(|_, one| !one.has_to_come());
        }
        Self { folder, ..seen }
    }

    pub fn save(&self) -> Result<()> {
        let (file, now) = (self.folder.join(FILE), serde_json::to_vec(self).map_err(Error::from)?);
        if fs::read(&file).is_ok_and(|text| text == now) {
            return Ok(());
        }
        fs::create_dir_all(&self.folder)?;
        Ok(write_whole(&file, &now)?)
    }

    /// The project isn't shared any more, or you've left it. What's in its own folder stays.
    pub fn forget(root: &Path, project: &str) -> Result<()> {
        match fs::remove_dir_all(root.join(FOLDER).join(project)) {
            Err(problem) if problem.kind() != ErrorKind::NotFound => Err(problem.into()),
            _ => Ok(()),
        }
    }

    pub fn is_there(&self, path: &str) -> bool {
        self.files.get(path).is_some_and(|one| !one.gone)
    }

    pub fn number_of(&self, path: &str) -> u64 {
        self.files.get(path).map_or(0, |one| one.number)
    }

    /// Where the words are kept. The path comes from the server, and can lead out of the folder.
    fn words_file(&self, path: &str) -> Option<PathBuf> {
        Place::of(path).map(|_| self.folder.join(WORDS).join(path))
    }

    /// The words as both sides had them. None if they never did.
    pub fn words(&self, path: &str) -> Option<String> {
        fs::read_to_string(self.words_file(path)?).ok()
    }

    /// Both sides have these words now.
    pub fn keep_words(&mut self, path: &str, number: u64, words: &str) -> Result<()> {
        if let Some(file) = self.words_file(path) {
            fs::create_dir_all(file.parent().unwrap_or(&file))?;
            write_whole(&file, words.as_bytes())?;
        }
        self.files.insert(path.into(), One { number, stamp: stand_in([words]), ..One::default() });
        Ok(())
    }

    pub fn is_gone(&mut self, path: &str, number: u64) {
        if let Some(file) = self.words_file(path) {
            let _ = fs::remove_file(file);
        }
        let one = self.files.entry(path.into()).or_default();
        (one.number, one.gone) = (number, true);
    }

    /// An empty folder for files on their way. It's on the same disk as the notes.
    pub fn coming(&self) -> Result<PathBuf> {
        let folder = self.folder.join(COMING);
        fs::create_dir_all(&folder)?;
        Ok(folder)
    }

    pub fn all_came(&self) {
        let _ = fs::remove_dir_all(self.folder.join(COMING));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTE: &str = "a/note.json";

    fn root() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("Town")).unwrap();
        root
    }

    #[test]
    fn it_comes_back_unless_the_projects_folder_is_gone() {
        let root = root();
        let mut seen = Seen::open(root.path(), "Town", "1");
        seen.keep_words(NOTE, 7, "words").unwrap();
        seen.number = 7;
        seen.save().unwrap();
        let mut seen = Seen::open(root.path(), "Town", "1");
        assert_eq!((seen.number, seen.number_of(NOTE), seen.words(NOTE).as_deref()), (7, 7, Some("words")));
        seen.is_gone(NOTE, 8);
        assert_eq!((seen.is_there(NOTE), seen.number_of(NOTE), seen.words(NOTE)), (false, 8, None));
        fs::remove_dir(root.path().join("Town")).unwrap();
        let seen = Seen::open(root.path(), "Town", "1");
        assert_eq!((seen.number, seen.files.len()), (0, 0));
        Seen::forget(root.path(), "Town").unwrap();
        Seen::forget(root.path(), "Town").unwrap();
    }

    #[test]
    fn a_newer_dogear_looks_again_at_what_this_one_didnt_understand() {
        let root = root();
        let mut seen = Seen::open(root.path(), "Town", "1");
        seen.keep_words(NOTE, 7, "words").unwrap();
        seen.files.insert("b/note.json".into(), One { number: 8, ..One::default() });
        (seen.number, seen.puzzled) = (8, "1".into());
        seen.save().unwrap();
        assert_eq!(Seen::open(root.path(), "Town", "1").number, 8);
        let newer = Seen::open(root.path(), "Town", "2");
        assert_eq!((newer.number, newer.number_of(NOTE), newer.number_of("b/note.json")), (0, 7, 0));
    }

    #[test]
    fn a_path_from_the_server_stays_in_the_folder() {
        let root = root();
        let other = root.path().join("Town/keep.md");
        fs::write(&other, "words").unwrap();
        let mut seen = Seen::open(root.path(), "Town", "1");
        seen.save().unwrap();
        let path = "../../../Town/keep.md";
        fs::create_dir_all(seen.folder.join(WORDS)).unwrap();
        assert!(seen.folder.join(WORDS).join(path).is_file());
        assert_eq!(seen.words(path), None);
        seen.keep_words(path, 1, "other").unwrap();
        seen.is_gone(path, 2);
        assert_eq!(fs::read_to_string(other).unwrap(), "words");
    }
}
