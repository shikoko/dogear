//! Does here what changed there: the files first, and then the words that are about them.

use std::time::{Duration, UNIX_EPOCH};

use dogear_notes::error::Error;
use dogear_notes::shared::place::Place;

use super::asks::Changed;
use super::follow::One;
use super::here::{Bundle, made_from};
use super::seen::One as Known;
use crate::Result;
use crate::what::about;

/// The links stop working after a while, so not too many are asked for at once.
const LINKS: usize = 40;

impl One<'_> {
    /// False if it was told to stop.
    pub fn take(&mut self, changed: Vec<Changed>, left: &mut dyn FnMut(usize) -> bool) -> Result<bool> {
        let is_note = |one: &Changed| one.text.is_some() && one.path.ends_with("/note.json");
        let mut notes = changed.iter().filter(|one| is_note(one)).count();
        for one in changed {
            if is_note(&one) {
                if !left(notes) {
                    return Ok(false);
                }
                notes -= 1;
            }
            let number = one.number;
            if let Some(path) = self.path_here(&one.path).map(ToString::to_string)
                && self.seen.number_of(&path) < number
            {
                self.take_one(&path, one)?;
            }
            self.seen.number = self.seen.number.max(number);
        }
        Ok(true)
    }

    fn take_one(&mut self, path: &str, Changed { number, text, size, at, .. }: Changed) -> Result<()> {
        // A small picture is only for an AI, and anything unknown is for a newer Dogear.
        let place = Place::of(path).filter(|_| made_from(path).is_none());
        match (place, text, size) {
            (Some(place), Some(text), _) => self.take_words(path, place, number, &text, at.unwrap_or_default()),
            (Some(place), None, Some(size)) => {
                self.expect(path, place, number, size);
                Ok(())
            }
            (Some(place), None, None) => {
                let before = self.seen.words(path);
                // If it was changed here since, it stays, and goes there again.
                self.store.lose(&self.project.here, place, before.as_deref())?;
                self.seen.is_gone(path, number);
                Ok(())
            }
            (None, None, None) => {
                self.seen.is_gone(path, number);
                Ok(())
            }
            (None, _, size) => {
                if made_from(path).is_none() {
                    self.seen.puzzled = self.version.to_string();
                }
                self.not_taken(path, number, size.unwrap_or_default());
                Ok(())
            }
        }
    }

    fn not_taken(&mut self, path: &str, number: u64, size: u64) {
        self.seen.files.insert(path.into(), Known { number, size, ..Known::default() });
    }

    fn take_words(&mut self, path: &str, place: Place, number: u64, text: &str, at: u64) -> Result<()> {
        if matches!(place, Place::Note(_) | Place::Film(_) | Place::Answers(_) | Place::TestRun(_) | Place::Page(_)) {
            let is_its = |other: &str| Place::of(other).is_some_and(|other| other != place && other.words() == place);
            let waits = |path: &str, one: &Known| is_its(path) && one.has_to_come() && made_from(path).is_none();
            let files = self.seen.files.iter().filter(|(path, one)| waits(path, one));
            let files = files.map(|(path, _)| path.clone()).collect();
            self.fetch(files)?;
        }
        let before = self.seen.words(path);
        let at = UNIX_EPOCH + Duration::from_millis(at);
        match self.store.take_words(&self.project.here, place, before.as_deref(), text, at) {
            Ok(()) => self.seen.keep_words(path, number, text),
            Err(problem @ Error::File(_)) => Err(problem.into()),
            // It isn't what this Dogear knows. Whatever is here stays, and nothing is sent in its place.
            Err(_) => {
                self.seen.puzzled = self.version.to_string();
                self.not_taken(path, number, 0);
                Ok(())
            }
        }
    }

    /// A file is there. It's fetched right before the words that name it, unless it's here already: it was there before,
    /// and this PC kept it when its room was given up.
    fn expect(&mut self, path: &str, place: Place, number: u64, size: u64) {
        let here = about(&self.store.place(&self.project.here, place));
        let known = self.seen.files.get(path);
        let is_new = known.is_none_or(|one| one.gone);
        if here.as_ref().is_some_and(|(_, stamp)| known.is_none_or(|one| one.stamp != *stamp)) {
            self.seen.own.insert(path.into());
        }
        let stamp = here.filter(|(its, _)| is_new && *its == size).map(|(_, stamp)| stamp).unwrap_or_default();
        self.seen.files.insert(path.into(), Known { number, gone: false, stamp, size });
    }

    /// Gets these files. One that can't be had now is tried again the next time.
    fn fetch(&mut self, paths: Vec<String>) -> Result<()> {
        if paths.is_empty() {
            return Ok(());
        }
        let coming = self.seen.coming()?;
        for paths in paths.chunks(LINKS) {
            let there: Vec<_> = paths.iter().map(|path| self.path_there(path)).collect();
            let links = self.server.links(&self.project.there, &there)?;
            for (path, link) in paths.iter().zip(links) {
                let (Some(place), Some(link), Some(known)) = (Place::of(path), link, self.seen.files.get_mut(path))
                else {
                    continue;
                };
                let came = coming.join("file");
                if !self.server.download(&link, &came)? || about(&came).map(|(size, _)| size) != Some(known.size) {
                    continue;
                }
                // Windows doesn't let a video be replaced while it's playing.
                let is_own = self.seen.own.remove(path);
                if let Ok(file) = self.store.take_file(&self.project.here, place, &came, is_own) {
                    known.stamp = about(&file).map(|(_, stamp)| stamp).unwrap_or_default();
                }
            }
        }
        self.seen.all_came();
        Ok(())
    }

    /// Files that the notes, films, test runs and pages here name, and that aren't here, or are older than there. False if there are none.
    pub fn fetch_the_rest(&mut self, bundles: &[Bundle]) -> Result<bool> {
        let named = bundles.iter().flat_map(|bundle| bundle.items.iter().map(|item| &item.path));
        let older = named.filter(|path| self.seen.files.get(*path).is_some_and(Known::has_to_come));
        let missing = bundles.iter().flat_map(|bundle| &bundle.missing).filter(|path| self.seen.is_there(path));
        let files: Vec<_> = older.chain(missing).filter(|path| made_from(path).is_none()).cloned().collect();
        let any = !files.is_empty();
        self.fetch(files)?;
        Ok(any)
    }
}
