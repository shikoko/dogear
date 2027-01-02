//! A project's wiki on disk: pages about how its app works. An AI writes each as `pages/<name>.md` in the project's folder.
//! What Dogear knows about it is beside it in `pages/<name>.json`, and its pictures are in `pages/<name>.pictures`.
//!
//! A page is never done, and nothing on it can be ticked. All that Dogear remembers of your reading is which change of each
//! page you saw last. That's in a file of its own, as in a shared project everyone reads for themselves.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::{Error, Result};
use crate::recycle::bin;
use crate::store::{Store, folder_name, folders, is_plain, write_whole};
use crate::wiki_form::{Page, read};
use crate::wiki_links::{page_name, wrong_name};

/// In the project's folder, beside the notes.
pub(crate) const FOLDER: &str = "pages";
/// The ending of a page's folder with its pictures.
pub(crate) const PICTURES: &str = "pictures";
/// What you've seen, by the pages' names. Only your own cloud copy has it too, for your iPhone.
const SEEN: &str = ".seen.json";
/// Where that is in a project's folder.
pub const READ: &str = "pages/.seen.json";
const GONE: &str = "That page isn't there any more.";
/// A page that you never open doesn't need all of them.
const MOST_CHANGES: usize = 20;

/// What Dogear knows about a page.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct Kept {
    /// When its text came last, with the time zone.
    pub at: String,
    /// What its `Changed:` lines said, the oldest first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<Change>,
    /// When an AI took it out of the wiki. Empty if it's in it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub archived: String,
    /// Anything else in the file, by a later Dogear, is left as it is.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Change {
    pub words: String,
    /// When, with the time zone.
    pub at: String,
}

/// The change of each page that you saw last, by when it was. Empty if there was none yet.
type Seen = BTreeMap<String, String>;

/// A page and where it is.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListedPage {
    pub project: String,
    #[serde(flatten)]
    pub page: Page,
    /// The folder with its pictures.
    pub pictures_in: PathBuf,
    /// When its text came last.
    pub at: String,
    /// You haven't opened it yet.
    pub is_new: bool,
    /// What changed since you opened it last, the oldest first.
    pub news: Vec<Change>,
    /// An AI took it out of the wiki.
    pub archived: bool,
    pub dead_end: bool,
    /// Why there's nothing on it, if the file can't be read.
    pub unreadable: String,
}

/// A picture that comes with a page: the name it gets there, and where it is now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewPicture {
    pub name: String,
    pub file: PathBuf,
}

/// What became of a page that was sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sent {
    /// There was none with this name.
    pub is_new: bool,
    /// It's marked as changed.
    pub is_news: bool,
}

/// All that's kept in one file, or nothing if it isn't there or can't be read.
fn kept<T: Default + for<'de> Deserialize<'de>>(file: &Path) -> T {
    let text = fs::read_to_string(file).unwrap_or_default();
    serde_json::from_str(text.trim_start_matches('\u{feff}')).unwrap_or_default()
}

impl Store {
    pub(crate) fn pages_folder(&self, project: &str) -> PathBuf {
        self.root().join(project).join(FOLDER)
    }

    /// The page's file, making sure it is one: these names come from the window, and from an AI.
    pub(crate) fn page_file(&self, project: &str, name: &str) -> Result<PathBuf> {
        let file = self.pages_folder(project).join(format!("{name}.md"));
        if is_plain(project) && wrong_name(name).is_none() && file.is_file() {
            Ok(file)
        } else {
            Err(Error::said(GONE))
        }
    }

    /// The projects that have a wiki with something in it.
    pub fn wikis(&self) -> Vec<String> {
        folders(self.root()).into_iter().map(|(project, _)| project).filter(|project| self.has_wiki(project)).collect()
    }

    pub fn has_wiki(&self, project: &str) -> bool {
        !page_files(&self.pages_folder(project)).is_empty()
    }

    /// Every page of every project, by their titles. The ones in the archive too.
    pub fn pages(&self) -> Vec<ListedPage> {
        folders(self.root()).into_iter().flat_map(|(project, _)| self.pages_of(&project)).collect()
    }

    /// The same, of one project.
    pub fn pages_of(&self, project: &str) -> Vec<ListedPage> {
        let folder = self.pages_folder(project);
        let names = page_files(&folder);
        if names.is_empty() {
            return Vec::new();
        }
        let seen: Seen = kept(&folder.join(SEEN));
        let mut pages: Vec<_> = names.iter().filter_map(|name| listed(project, &folder, name, &seen)).collect();
        pages.sort_by_cached_key(|it| (it.page.title.to_lowercase(), it.page.name.clone()));
        pages
    }

    pub fn page(&self, project: &str, name: &str) -> Result<ListedPage> {
        self.page_file(project, name)?;
        let folder = self.pages_folder(project);
        listed(project, &folder, name, &kept(&folder.join(SEEN))).ok_or_else(|| Error::said(GONE))
    }

    /// Dogear keeps which changes you saw of this project's pages. In the cloud copy it only has that of the one whose it is.
    pub fn knows_what_you_read(&self, project: &str) -> bool {
        self.pages_folder(project).join(SEEN).is_file()
    }

    /// What it keeps of that, as it's sent to the cloud copy. None if the project has no wiki.
    pub fn what_you_read(&self, project: &str) -> Option<String> {
        let folder = self.pages_folder(project);
        folder.is_dir().then(|| fs::read_to_string(folder.join(SEEN)).unwrap_or_else(|_| "{}".into()))
    }

    /// Its text as it was sent.
    pub fn page_text(&self, project: &str, name: &str) -> Result<String> {
        Ok(fs::read_to_string(self.page_file(project, name)?)?)
    }

    /// Saves a page. One with the same name is replaced, and comes out of the archive. It's marked as changed only if it says
    /// so in other words than before. `text` has each picture by the name it has there.
    pub fn put_page(&self, project: &str, text: &str, new: &[NewPicture], at: DateTime<Local>) -> Result<Sent> {
        let project = folder_name(project);
        let page = read(text);
        if let Some(wrong) = wrong_name(&page.name) {
            return Err(Error::said(wrong));
        }
        let _turn = self.turn();
        let folder = self.pages_folder(&project);
        fs::create_dir_all(&folder)?;
        self.put_pictures(&project, &page.name, new)?;
        let file = folder.join(format!("{}.md", page.name));
        let before = fs::read_to_string(&file).ok();
        let about = file.with_extension("json");
        let mut now: Kept = kept(&about);
        let was = before.as_deref().map(read);
        let is_news = was.as_ref().is_some_and(|was| !page.changed.is_empty() && was.changed != page.changed);
        let had = was.map(|was| was.pictures).unwrap_or_default();
        if is_news {
            now.changes.push(Change { words: page.changed.clone(), at: at.to_rfc3339() });
            let over = now.changes.len().saturating_sub(MOST_CHANGES);
            now.changes.drain(..over);
        }
        (now.at, now.archived) = (at.to_rfc3339(), String::new());
        write_whole(&file, text.as_bytes())?;
        write_whole(&about, &serde_json::to_vec_pretty(&now)?)?;
        self.drop_wiki_pictures(&project, &page.name, &had, &page.pictures)?;
        Ok(Sent { is_new: before.is_none(), is_news })
    }

    /// Takes a page out of the wiki, or puts it back. Nothing of it is deleted.
    pub fn archive_page(&self, project: &str, name: &str, at: Option<DateTime<Local>>) -> Result<()> {
        let _turn = self.turn();
        let about = self.page_file(project, name)?.with_extension("json");
        let mut now: Kept = kept(&about);
        now.archived = at.map(|at| at.to_rfc3339()).unwrap_or_default();
        write_whole(&about, &serde_json::to_vec_pretty(&now)?)
    }

    /// You opened it, so it's neither new nor changed any more. False if it wasn't.
    pub fn open_page(&self, project: &str, name: &str) -> Result<bool> {
        let _turn = self.turn();
        let about: Kept = kept(&self.page_file(project, name)?.with_extension("json"));
        let last = about.changes.last().map(|change| change.at.clone()).unwrap_or_default();
        self.change_seen(project, |seen| seen.insert(name.into(), last.clone()) != Some(last))
    }

    fn change_seen(&self, project: &str, change: impl FnOnce(&mut Seen) -> bool) -> Result<bool> {
        let file = self.pages_folder(project).join(SEEN);
        let mut seen: Seen = kept(&file);
        let is_other = change(&mut seen);
        if is_other {
            write_whole(&file, &serde_json::to_vec_pretty(&seen)?)?;
        }
        Ok(is_other)
    }

    /// To the Recycle Bin, with its pictures.
    pub fn bin_page(&self, project: &str, name: &str) -> Result<()> {
        let _turn = self.turn();
        let file = self.page_file(project, name)?;
        bin(&file)?;
        self.forget_page(project, name, bin)
    }

    /// Everything that was kept beside a page that's gone.
    pub(crate) fn forget_page(&self, project: &str, name: &str, bin: impl Fn(&Path) -> Result<()>) -> Result<()> {
        let beside = [self.pages_folder(project).join(format!("{name}.json")), self.wiki_pictures(project, name)];
        beside.iter().filter(|kept| kept.exists()).try_for_each(|kept| bin(kept))?;
        self.change_seen(project, |seen| seen.remove(name).is_some()).map(drop)
    }

    /// The names in a project that links go to, without the ones in the archive.
    pub fn page_names(&self, project: &str) -> BTreeSet<String> {
        self.pages_of(project).into_iter().filter(|it| !it.archived).map(|it| it.page.name).collect()
    }

    pub(crate) fn hash_pages(&self, hasher: &mut impl Hasher) {
        for (_, project) in folders(self.root()) {
            let mut files: Vec<(PathBuf, Option<SystemTime>)> = fs::read_dir(project.join(FOLDER))
                .into_iter()
                .flatten()
                .flatten()
                .map(|file| (file.path(), file.metadata().and_then(|about| about.modified()).ok()))
                .collect();
            files.sort();
            files.hash(hasher);
        }
    }
}

/// What two PCs know about a page, once it's one again: every change that either had, and the rest from the cloud copy.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn both(here: &str, there: &str) -> Result<String> {
    let (here, mut both): (Kept, Kept) = (serde_json::from_str(here)?, serde_json::from_str(there)?);
    let new: Vec<_> = here.changes.into_iter().filter(|change| !both.changes.contains(change)).collect();
    both.changes.extend(new);
    both.changes.sort_by_cached_key(|change| DateTime::parse_from_rfc3339(&change.at).ok());
    Ok(serde_json::to_string_pretty(&both)?)
}

/// The names of the pages in a wiki's folder.
fn page_files(folder: &Path) -> Vec<String> {
    let files =
        fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|file| file.file_name().into_string().ok());
    let mut names: Vec<_> = files.filter_map(|name| Some(name.strip_suffix(".md")?.to_string())).collect();
    names.retain(|name| wrong_name(name).is_none());
    names
}

/// None if there's no such page.
fn listed(project: &str, folder: &Path, name: &str, seen: &Seen) -> Option<ListedPage> {
    let file = folder.join(format!("{name}.md"));
    let (page, unreadable) = match fs::read_to_string(&file) {
        Ok(text) => (read(&text), String::new()),
        Err(problem) if problem.kind() == ErrorKind::NotFound => return None,
        Err(problem) => (Page::default(), format!("The page couldn't be read: {problem}")),
    };
    // Its file says what it's called, as someone can have changed what's in it.
    let title = if page.title.is_empty() { name.into() } else { page.title };
    let page = Page { name: page_name(name), title, ..page };
    let about: Kept = kept(&file.with_extension("json"));
    let last = seen.get(name);
    let after = last.map(|last| about.changes.iter().position(|change| change.at == *last).map_or(0, |at| at + 1));
    Some(ListedPage {
        project: project.into(),
        dead_end: unreadable.is_empty() && page.is_dead_end(),
        page,
        pictures_in: file.with_extension(PICTURES),
        at: about.at,
        is_new: last.is_none(),
        news: after.map(|after| about.changes[after..].to_vec()).unwrap_or_default(),
        archived: !about.archived.is_empty(),
        unreadable,
    })
}

#[cfg(test)]
#[path = "wiki_tests.rs"]
mod tests;
