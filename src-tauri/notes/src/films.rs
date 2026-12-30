//! The preview films an AI sent, of something that isn't in the app yet. Each has a folder in its project's `films`, with
//! a `film.json` and all of its versions, the oldest first. What you say about one is a note like any other (note.rs).

use std::fs;
use std::hash::{Hash, Hasher};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::after;
use crate::draft::Draft;
use crate::error::{Error, Result};
use crate::film_frame;
use crate::fix_files::is_same_file;
use crate::names::slug;
use crate::recycle::bin;
use crate::store::{Store, folder_name, folders, is_plain, write_whole};

/// In the project's folder, beside the notes.
const FOLDER: &str = "films";
const FILE: &str = "film.json";
const GONE: &str = "That film isn't there any more.";
const LONGEST_TITLE: usize = 120;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Film {
    pub title: String,
    /// The first one is version 1.
    pub versions: Vec<Version>,
    /// Anything else in the file, by a later Dogear, is left as it is.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Version {
    pub file: String,
    /// When it came, with the time zone.
    pub at: String,
    /// What to look for, in the AI's words.
    pub look: String,
    /// How long one of its pictures shows, in seconds. 0 if the file doesn't say.
    pub frame: f64,
    /// When you said that it looks right.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub right_at: String,
    /// When you said that it needs changes. For a shared project one person can say this and another one that it looks
    /// right. Then it needs changes.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub wrong_at: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// What you say about a version once you're through with it. Your notes on it say what's wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FilmAnswer {
    Right,
    Wrong,
}

/// A film and where it is. One whose file can't be read is still listed, saying why.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListedFilm {
    pub project: String,
    pub name: String,
    pub folder: PathBuf,
    #[serde(flatten)]
    pub film: Film,
    pub unreadable: String,
}

/// The moment in a film that a note is about. It's in the note.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Moment {
    pub name: String,
    pub title: String,
    /// From 1.
    pub version: usize,
    pub seconds: f64,
    /// Which picture of the film it is, from 1. 0 if that isn't known.
    pub frame: u32,
}

/// A film as an AI sends it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NewFilm {
    /// The name of the film that it's a newer version of. Without one, it's a newer version of the one with this title.
    pub film: String,
    pub title: String,
    pub look: String,
    /// The full path, wherever the AI saved it.
    pub video: String,
}

/// What became of it.
pub struct Sent {
    pub film: ListedFilm,
    /// It's the same as the newest version there was.
    pub same: bool,
}

impl Version {
    /// What you said about it, and when.
    pub fn answer(&self) -> Option<(FilmAnswer, &str)> {
        let all = [(FilmAnswer::Wrong, &self.wrong_at), (FilmAnswer::Right, &self.right_at)];
        all.into_iter().find(|(_, at)| !at.is_empty()).map(|(answer, at)| (answer, at.as_str()))
    }
}

impl ListedFilm {
    /// The number of its newest version. 0 if it has none.
    pub fn version(&self) -> usize {
        self.film.versions.len()
    }

    /// What you said about its newest version, and when.
    pub fn answer(&self) -> Option<(FilmAnswer, &str)> {
        self.film.versions.last()?.answer()
    }

    fn at(&self) -> Option<DateTime<chrono::FixedOffset>> {
        DateTime::parse_from_rfc3339(&self.film.versions.last()?.at).ok()
    }
}

impl Moment {
    /// "2.00 s, frame 49".
    pub fn when(&self) -> String {
        let frame = if self.frame > 0 { format!(", frame {}", self.frame) } else { String::new() };
        format!("{:.2} s{frame}", self.seconds)
    }

    /// Which film, and where in it.
    pub fn in_words(&self) -> String {
        format!("the film `{}` (\"{}\"), version {}, at {}", self.name, self.title, self.version, self.when())
    }
}

impl NewFilm {
    fn tidy(self) -> Result<Self> {
        let line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let film = self.film.trim().trim_matches(['`', '"']).to_string();
        let tidy = Self { film, title: line(&self.title), look: line(&self.look), video: self.video.trim().into() };
        if tidy.title.is_empty() || tidy.title.chars().count() > LONGEST_TITLE {
            return Err(Error::said(format!(
                "Give the film a `title` of {LONGEST_TITLE} letters at most: what happens in it, like \"The dog jumps off a wall\"."
            )));
        }
        if tidy.look.is_empty() {
            return Err(Error::said("Say in `look` what the person should look for, in a sentence."));
        }
        if tidy.video.is_empty() {
            return Err(Error::said("Give the film itself in `video`."));
        }
        Ok(tidy)
    }
}

impl Store {
    /// Every film, the one that came last first.
    pub fn films(&self) -> Vec<ListedFilm> {
        let mut films: Vec<_> = folders(self.root())
            .into_iter()
            .flat_map(|(project, folder)| {
                let films = folders(&folder.join(FOLDER)).into_iter();
                films.filter_map(move |(name, folder)| listed(&project, name, folder))
            })
            .collect();
        films.sort_by_key(|film| std::cmp::Reverse(film.at()));
        films
    }

    pub fn film(&self, project: &str, name: &str) -> Result<ListedFilm> {
        let folder = self.film_folder(project, name)?;
        listed(project, name.into(), folder).ok_or_else(|| Error::said(GONE))
    }

    /// Makes sure it is one: these names come from the window, and from an AI.
    pub fn film_folder(&self, project: &str, name: &str) -> Result<PathBuf> {
        let folder = self.root().join(project).join(FOLDER).join(name);
        if is_plain(project) && is_plain(name) && folder.join(FILE).is_file() {
            Ok(folder)
        } else {
            Err(Error::said(GONE))
        }
    }

    /// Adds a film, or a newer version of one. The older versions stay, with what was said about them.
    pub fn add_film(&self, project: &str, new: NewFilm, at: DateTime<Local>) -> Result<Sent> {
        self.put_film(project, None, new, at)
    }

    /// The same, for one that has its name already: it was sent to the cloud copy.
    pub(crate) fn add_film_as(&self, project: &str, name: &str, new: NewFilm, at: DateTime<Local>) -> Result<Sent> {
        if !is_plain(name) {
            return Err(Error::said(GONE));
        }
        self.put_film(project, Some(name), new, at)
    }

    fn put_film(&self, project: &str, name: Option<&str>, new: NewFilm, at: DateTime<Local>) -> Result<Sent> {
        let new = new.tidy()?;
        let (video, kind) = after::video(&new.video)?;
        let frame = film_frame::of(&video, kind);
        let films = self.root().join(folder_name(project)).join(FOLDER);
        fs::create_dir_all(&films)?;
        // Copied before it's this one's turn, as it can take a while.
        let draft = Draft::copy(&video, &films, "film")?;

        let _turn = self.turn();
        let name = name.map_or_else(|| self.name_for(project, &new), |name| Ok(name.into()))?;
        let folder = films.join(&name);
        let mut film = if folder.join(FILE).is_file() { read(&folder)? } else { Film::default() };
        let version = Version { at: at.to_rfc3339(), look: new.look, frame, ..Version::default() };
        // What an AI did in the cloud copy can come here twice.
        let came = |it: &Version| it.at == version.at && is_same_file(draft.path(), &folder.join(&it.file));
        if film.versions.iter().any(came) {
            return Ok(Sent { film: self.film(project, &name)?, same: true });
        }
        let newest = film.versions.last_mut().filter(|newest| is_same_file(draft.path(), &folder.join(&newest.file)));
        let same = newest.is_some();
        if let Some(newest) = newest {
            newest.look = version.look;
        } else {
            fs::create_dir_all(&folder)?;
            let is_taken = |number: &usize| film.versions.iter().any(|it| it.file.starts_with(&format!("{number}.")));
            let number = (film.versions.len() + 1..).find(|number| !is_taken(number)).unwrap_or_default();
            let file = draft.keep(&folder, &format!("{number}.{}", kind.ending()))?;
            film.versions.push(Version { file, ..version });
        }
        film.title = new.title;
        write(&folder, &film)?;
        Ok(Sent { film: self.film(project, &name)?, same })
    }

    /// The film that a new one is a version of, or a name that no film has.
    fn name_for(&self, project: &str, new: &NewFilm) -> Result<String> {
        let films: Vec<_> = self.films().into_iter().filter(|it| it.project == project).collect();
        if !new.film.is_empty() {
            let found = films.iter().find(|it| it.name.eq_ignore_ascii_case(&new.film));
            return found.map(|it| it.name.clone()).ok_or_else(|| {
                let names: Vec<_> = films.iter().map(|it| format!("`{}`", it.name)).collect();
                let names = if names.is_empty() { "none yet".into() } else { names.join(", ") };
                Error::said(format!(
                    "There's no film called \"{}\" for {project}. Its films: {names}. Leave `film` out for a new one.",
                    new.film
                ))
            });
        }
        if let Some(same) = films.iter().find(|it| it.film.title.to_lowercase() == new.title.to_lowercase()) {
            return Ok(same.name.clone());
        }
        let name = folder_name(&slug(&new.title));
        let taken = |name: &str| self.root().join(project).join(FOLDER).join(name).exists();
        let others = (2..).map(|number| format!("{name} {number}"));
        Ok([name.clone()].into_iter().chain(others).find(|name| !taken(name)).unwrap_or(name))
    }

    /// You said that a version looks right or needs changes, or took that back.
    pub fn answer_film(&self, project: &str, name: &str, version: usize, answer: Option<FilmAnswer>) -> Result<()> {
        let _turn = self.turn();
        let folder = self.film_folder(project, name)?;
        let mut film = read(&folder)?;
        let version =
            version.checked_sub(1).and_then(|at| film.versions.get_mut(at)).ok_or_else(|| Error::said(GONE))?;
        let at = |this| if answer == Some(this) { Local::now().to_rfc3339() } else { String::new() };
        (version.right_at, version.wrong_at) = (at(FilmAnswer::Right), at(FilmAnswer::Wrong));
        write(&folder, &film)
    }

    /// The moment as a note has it. The version has to be there.
    pub fn moment(&self, project: &str, name: &str, moment: Moment) -> Result<Moment> {
        let film = self.film(project, name)?;
        if moment.version == 0 || moment.version > film.version() {
            return Err(Error::said(GONE));
        }
        Ok(Moment { name: film.name, title: film.film.title, seconds: moment.seconds.max(0.0), ..moment })
    }

    /// All of its versions, to the Recycle Bin. The notes on it stay.
    pub fn bin_film(&self, project: &str, name: &str) -> Result<()> {
        let _turn = self.turn();
        bin(&self.film_folder(project, name)?)
    }

    pub(crate) fn hash_films(&self, hasher: &mut impl Hasher) {
        for (_, project) in folders(self.root()) {
            for (_, folder) in folders(&project.join(FOLDER)) {
                let changed = fs::metadata(folder.join(FILE)).and_then(|file| file.modified()).ok();
                (folder, changed).hash(hasher);
            }
        }
    }
}

pub(crate) fn read(folder: &Path) -> Result<Film> {
    let text = fs::read_to_string(folder.join(FILE))?;
    Ok(serde_json::from_str(text.trim_start_matches('\u{feff}'))?)
}

pub(crate) fn write(folder: &Path, film: &Film) -> Result<()> {
    write_whole(&folder.join(FILE), &serde_json::to_vec_pretty(film)?)
}

/// None if there's no film in the folder.
fn listed(project: &str, name: String, folder: PathBuf) -> Option<ListedFilm> {
    let (film, unreadable) = match read(&folder) {
        Ok(film) => (film, String::new()),
        Err(Error::File(problem)) if problem.kind() == ErrorKind::NotFound => return None,
        Err(problem) => (Film { title: name.clone(), ..Film::default() }, problem.to_string()),
    };
    Some(ListedFilm { project: project.into(), name, folder, film, unreadable })
}

#[cfg(test)]
#[path = "films_tests.rs"]
mod tests;
