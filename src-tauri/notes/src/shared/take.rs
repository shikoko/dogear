//! Puts what came from the cloud copy in its place here: words, a file, or that something is gone. `before` is how both
//! sides had it last. If it's something else here now, somebody changed it here since, and both changes stay.

use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::Local;

use super::place::Place;
use super::{lines, merge};
use crate::cases;
use crate::error::{Error, Result};
use crate::films::Film;
use crate::fix_files::{inside, is_same_file};
use crate::note::{Note, Status};
use crate::plan;
use crate::plan_answers::Answers;
use crate::plan_pictures::PICTURES;
use crate::recycle::bin;
use crate::store::{Store, read as read_note, write_page, write_whole};
use crate::test_run::{self, RUN, TestRun};
use crate::turns::Turn;
use crate::wiki;

/// The words in a file here. None if there's no such file: anything else that's wrong with it mustn't look like that.
pub fn words(file: &Path) -> Result<Option<String>> {
    match fs::read_to_string(file) {
        Ok(text) => Ok(Some(text.trim_start_matches('\u{feff}').to_string())),
        Err(problem) if problem.kind() == ErrorKind::NotFound => Ok(None),
        Err(problem) => Err(problem.into()),
    }
}

/// What the words are from now on, if that's something else than there is.
fn now(
    here: Option<&str>,
    before: Option<&str>,
    there: &str,
    both: impl FnOnce(&str, &str) -> Result<String>,
) -> Result<Option<String>> {
    match here {
        Some(here) if here == there => Ok(None),
        // Deleted here, and changed there since: then it's needed.
        None => Ok(Some(there.into())),
        Some(here) if Some(here) == before => Ok(Some(there.into())),
        Some(here) => both(before.unwrap_or("{}"), here).map(Some),
    }
}

impl Store {
    /// Where a file of a shared project is here.
    pub fn place(&self, project: &str, place: Place) -> PathBuf {
        self.root().join(project).join(place.path())
    }

    /// `at` is when it was changed there. Something that isn't what it should be is refused, and changes nothing.
    pub fn take_words(
        &self,
        project: &str,
        place: Place,
        before: Option<&str>,
        there: &str,
        at: SystemTime,
    ) -> Result<()> {
        let file = self.place(project, place);
        let folder = file.parent().unwrap_or(&file);
        let _turn = self.turn_for(place);
        let here = words(&file)?;
        let here = here.as_deref();
        let new = match place {
            Place::Note(_) => {
                serde_json::from_str::<Note>(there)?;
                let (time, me) = (Local::now().to_rfc3339(), self.who(project).me);
                now(here, before, there, |before, here| merge::notes(before, here, there, &time, me))?
            }
            Place::Answers(_) => {
                serde_json::from_str::<Answers>(there)?;
                now(here, before, there, |before, here| merge::answers(before, here, there))?
            }
            Place::Film(_) => {
                serde_json::from_str::<Film>(there)?;
                now(here, before, there, |before, here| merge::films(before, here, there))?
            }
            Place::TestRun(_) => {
                serde_json::from_str::<TestRun>(there)?;
                now(here, before, there, |_, here| test_run::both(here, there))?
            }
            Place::AboutPage(_) => now(here, before, there, |_, here| wiki::both(here, there))?,
            Place::AboutCase(_) => now(here, before, there, |before, here| cases::both(before, here, there))?,
            // An agent writes one as a whole, so two that came at once aren't mixed.
            Place::Page(_) | Place::Case(_) => now(here, before, there, |_, _| Ok(there.into()))?,
            Place::Plan(_) => {
                let both = |here: &str| lines::merged(before.unwrap_or_default(), here, there);
                let is_plan = |text: &String| plan::read(text).steps().next().is_some();
                now(here, before, there, |_, here| {
                    Ok(Some(both(here)).filter(is_plan).unwrap_or_else(|| there.into()))
                })?
            }
            Place::Earlier(..) => {
                if let Some(here) = here.filter(|here| *here != there) {
                    // What was said here before the plan changed, while that happened there too.
                    let next = (1..).map(|number| folder.join(format!("{number}.md"))).find(|file| !file.exists());
                    next.map_or(Ok(()), |next| write_whole(&next, here.as_bytes()))?;
                }
                Some(there.to_string())
            }
            Place::Runs(name) => return self.take_runs(project, name, there),
            Place::NoteFile(..)
            | Place::PlanPicture(..)
            | Place::RunFile(..)
            | Place::FilmFile(..)
            | Place::PagePicture(..) => return Err(Error::said("That isn't words.")),
        };
        let Some(new) = new else { return Ok(()) };
        fs::create_dir_all(folder)?;
        write_whole(&file, new.as_bytes())?;
        if matches!(place, Place::Note(_)) {
            let note = read_note(folder)?;
            let had: Note = here.and_then(|here| serde_json::from_str(here).ok()).unwrap_or_default();
            let names = note.files_to_share();
            // Nothing else would ever tidy up what no note names any more, such as an old video.
            for name in had.files_to_share().into_iter().filter(|name| !names.contains(name)) {
                inside(folder, name).map_or(Ok(()), fs::remove_file)?;
            }
            write_page(folder, &note)?;
        } else {
            if let Place::Answers(name) = place {
                self.find_pictures(project, name, &serde_json::from_str(&new)?)?;
            }
            // Which plan is the newest, and whether it changed since you answered it, comes from this.
            OpenOptions::new().write(true).open(&file)?.set_modified(at.min(SystemTime::now()))?;
        }
        Ok(())
    }

    /// Moves a picture or a video that came to where it belongs, and gives its place. `is_own` if there's one here that
    /// isn't there yet.
    pub fn take_file(&self, project: &str, place: Place, came: &Path, is_own: bool) -> Result<PathBuf> {
        let file = self.place(project, place);
        let folder = file.parent().unwrap_or(&file);
        if let Place::FilmFile(name, _) = place
            && is_own
            && file.is_file()
            && !is_same_file(came, &file)
        {
            self.copy_film(project, name)?;
        }
        fs::create_dir_all(folder)?;
        fs::rename(came, &file)?;
        Ok(file)
    }

    /// Two versions of a film came at once, one here and one there. The one from here stays in a film of its own.
    fn copy_film(&self, project: &str, name: &str) -> Result<()> {
        let _turn = self.turn();
        let folder = self.film_folder(project, name)?;
        let others = (2..).map(|number| folder.with_file_name(format!("{name} {number}")));
        let Some(other) = others.into_iter().find(|folder| !folder.exists()) else { return Ok(()) };
        fs::create_dir_all(&other)?;
        for file in fs::read_dir(&folder)?.flatten().filter(|file| file.path().is_file()) {
            fs::copy(file.path(), other.join(file.file_name()))?;
        }
        Ok(())
    }

    /// Somebody deleted it. It goes to the Recycle Bin here too, unless it was changed here since: then it stays, and false
    /// is given.
    pub fn lose(&self, project: &str, place: Place, before: Option<&str>) -> Result<bool> {
        self.lose_with(project, place, before, bin)
    }

    fn lose_with(
        &self,
        project: &str,
        place: Place,
        before: Option<&str>,
        bin: impl Fn(&Path) -> Result<()>,
    ) -> Result<bool> {
        let file = self.place(project, place);
        let folder = file.parent().unwrap_or(&file);
        if let Place::Note(_) = place
            && read_note(folder).is_ok_and(|note| note.status == Status::Fixed)
        {
            // The statistics still know about it, as when it goes by itself (old_notes.rs).
            self.fixed()?;
        }
        let _turn = self.turn_for(place);
        if place.is_file() {
            // A fixed note keeps its files here for a while, and only gives up its room there.
            if !self.has(project, place) && file.is_file() {
                fs::remove_file(&file)?;
            }
            return Ok(true);
        }
        let Some(here) = words(&file)? else { return Ok(true) };
        if matches!(place, Place::Note(_) | Place::Film(_) | Place::Plan(_) | Place::Page(_) | Place::Case(_))
            && Some(here.as_str()) != before
        {
            return Ok(false);
        }
        match place {
            Place::Note(id) => {
                self.keep_answers(project, id)?;
                bin(folder)?;
            }
            Place::Film(_) => bin(folder)?,
            Place::Plan(_) => {
                bin(&file)?;
                let beside = ["json", "printed", "earlier", PICTURES, RUN].map(|ending| file.with_extension(ending));
                beside.iter().filter(|kept| kept.exists()).try_for_each(|kept| bin(kept))?;
            }
            Place::Page(name) => {
                bin(&file)?;
                self.forget_page(project, name, bin)?;
            }
            Place::Case(_) => {
                bin(&file)?;
                Some(file.with_extension("json")).filter(|about| about.exists()).map_or(Ok(()), |about| bin(&about))?;
            }
            _ => fs::remove_file(&file)?,
        }
        Ok(true)
    }

    fn turn_for(&self, place: Place) -> Turn<'_> {
        match place {
            Place::Note(_) | Place::NoteFile(..) | Place::Film(_) | Place::FilmFile(..) => self.turn(),
            Place::Page(_) | Place::AboutPage(_) | Place::PagePicture(..) => self.turn(),
            _ => self.turn_to_answer(),
        }
    }

    /// Whether the words of a note, a film, a page or a test run, or your answers to a plan, name this file.
    fn has(&self, project: &str, place: Place) -> bool {
        match place {
            Place::NoteFile(id, name) => self
                .one(project, id)
                .is_ok_and(|it| !it.unreadable.is_empty() || it.note.files_to_share().contains(&name)),
            Place::FilmFile(name, file) => self.film(project, name).is_ok_and(|film| {
                !film.unreadable.is_empty() || film.film.versions.iter().any(|version| version.file == file)
            }),
            Place::PlanPicture(name, file) => {
                let answers = self.place(project, Place::Answers(name));
                answers.exists() && Answers::read(&answers).map_or(true, |answers| answers.pictures.contains_key(file))
            }
            Place::RunFile(name, file) => {
                self.plan(project, name).is_ok_and(|plan| plan.run.is_some_and(|run| run.has(file)))
            }
            Place::PagePicture(name, file) => self.page(project, name).is_ok_and(|it| {
                !it.unreadable.is_empty() || it.page.pictures.iter().any(|picture| picture.file == file)
            }),
            _ => false,
        }
    }
}

#[cfg(test)]
#[path = "take_tests.rs"]
mod tests;
