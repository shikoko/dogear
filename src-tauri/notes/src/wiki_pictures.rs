//! The pictures of a wiki's pages. Each page has a folder for its own, `pages/<name>.pictures`, and a picture stays there for
//! as long as the page has it.

use std::fs;
use std::path::PathBuf;

use crate::after;
use crate::done::stand_in_of;
use crate::draft::Draft;
use crate::error::Result;
use crate::names::slug;
use crate::store::{Store, is_plain};
use crate::wiki::{NewPicture, PICTURES};
use crate::wiki_form::{Picture, Top, lines_of};

impl Store {
    pub(crate) fn wiki_pictures(&self, project: &str, page: &str) -> PathBuf {
        self.pages_folder(project).join(format!("{page}.{PICTURES}"))
    }

    /// Where a page's picture is, if it has it.
    pub fn wiki_picture(&self, project: &str, page: &str, name: &str) -> Option<PathBuf> {
        let file = self.wiki_pictures(project, page).join(name);
        ([project, page, name].into_iter().all(is_plain) && file.is_file()).then_some(file)
    }

    /// The same, if any page of the project has it.
    pub(crate) fn picture_of_any(&self, project: &str, name: &str) -> Option<PathBuf> {
        let has = |page: &crate::wiki::ListedPage| self.wiki_picture(project, &page.page.name, name);
        self.pages_of(project).iter().find_map(has)
    }

    /// Copies the ones that aren't there yet.
    pub(crate) fn put_pictures(&self, project: &str, page: &str, new: &[NewPicture]) -> Result<()> {
        let folder = self.wiki_pictures(project, page);
        for (number, picture) in new.iter().enumerate() {
            if !is_plain(&picture.name) || folder.join(&picture.name).exists() {
                continue;
            }
            fs::create_dir_all(&folder)?;
            Draft::copy(&picture.file, &folder, &format!("page-{number}"))?.keep(&folder, &picture.name)?;
        }
        Ok(())
    }

    /// Deletes the pictures that a page had and hasn't any more.
    pub(crate) fn drop_wiki_pictures(&self, project: &str, page: &str, had: &[Picture], has: &[Picture]) -> Result<()> {
        for picture in had.iter().filter(|it| !has.iter().any(|now| now.file == it.file)) {
            self.wiki_picture(project, page, &picture.file).map_or(Ok(()), fs::remove_file)?;
        }
        Ok(())
    }
}

/// A picture on this computer, with the name it gets: the start of its own, and something that's different for every other
/// picture. So the same one is there once, whatever it's called.
pub(crate) fn from_here(path: &str) -> Result<NewPicture> {
    let (file, kind) = after::picture(path)?;
    let stem = file.file_stem().and_then(|stem| stem.to_str()).map(slug).unwrap_or_default();
    let mark = stand_in_of(fs::read(&file)?);
    let name = format!("{stem}-{mark}.{}", kind.ending());
    Ok(NewPicture { name: name.trim_start_matches('-').into(), file })
}

/// The page's text with other names for its pictures.
pub(crate) fn renamed(text: &str, name: impl Fn(&str) -> String) -> String {
    let page = crate::wiki_form::read(text);
    let places = page.top.get(&Top::Picture).cloned().unwrap_or_default();
    let mut lines: Vec<String> = lines_of(text).into_iter().map(str::to_string).collect();
    for (at, picture) in places.into_iter().zip(&page.pictures) {
        let new = name(&picture.file);
        if new != picture.file {
            lines[at] = line(&Picture { file: new, words: picture.words.clone() });
        }
    }
    lines.join("\n") + "\n"
}

/// The whole line for a picture.
pub(crate) fn line(picture: &Picture) -> String {
    let words = if picture.words.is_empty() { String::new() } else { format!(": {}", picture.words) };
    format!("{} {}{words}", Top::Picture.name(), picture.file)
}
