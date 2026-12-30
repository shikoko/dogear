//! Puts right the films that have versions twice. Until 2026-12-30, Dogear could do again what an AI had done in the cloud
//! copy, and then a film with versions 1 and 2 got them once more, as 3 and 4.

use std::fs;

use chrono::DateTime;

use crate::error::Result;
use crate::films::{Film, ListedFilm, Version, read, write};
use crate::fix_files::is_same_file;
use crate::store::Store;

impl Version {
    /// When you said what you think of it.
    fn answered(&self) -> Option<DateTime<chrono::FixedOffset>> {
        DateTime::parse_from_rfc3339(self.answer()?.1).ok()
    }
}

impl Store {
    /// What you said about the second one counts for the first one, and your notes on it are about the first one then.
    pub fn tidy_films(&self) {
        for film in self.films().into_iter().filter(|film| film.unreadable.is_empty()) {
            // If one can't be put right now, it's tried again later.
            let _ = self.tidy_film(&film);
        }
    }

    fn tidy_film(&self, listed: &ListedFilm) -> Result<()> {
        let firsts = firsts(listed);
        if firsts.iter().enumerate().all(|(at, first)| at == *first) {
            return Ok(());
        }
        let mut number = vec![0; firsts.len()];
        for at in 0..firsts.len() {
            let is_first = firsts[at] == at;
            number[at] = if is_first { number[..at].iter().max().unwrap_or(&0) + 1 } else { number[firsts[at]] };
        }
        // The notes go first: a film that's right isn't looked at again.
        for note in self.list().into_iter().filter(|it| it.project == listed.project) {
            let Some(moment) = note.note.film.filter(|its| its.name == listed.name) else { continue };
            let version = moment.version.checked_sub(1).and_then(|at| number.get(at)).copied();
            if let Some(version) = version.filter(|version| *version != moment.version) {
                self.change_page(&note.project, &note.id, |note| {
                    if let Some(moment) = &mut note.film {
                        moment.version = version;
                    }
                })?;
            }
        }
        let _turn = self.turn();
        let mut film = read(&listed.folder)?;
        // Something can have been said about it meanwhile, but its versions are the same ones.
        if film.versions.len() != firsts.len() {
            return Ok(());
        }
        let again = without_the_second_ones(&mut film, &firsts);
        write(&listed.folder, &film)?;
        for file in again.iter().filter(|file| film.versions.iter().all(|version| version.file != **file)) {
            let _ = fs::remove_file(listed.folder.join(file));
        }
        Ok(())
    }
}

/// For each version, which one it is the first time, from 0.
fn firsts(ListedFilm { film, folder, .. }: &ListedFilm) -> Vec<usize> {
    let is_same = |one: &Version, other: &Version| {
        !one.at.is_empty() && one.at == other.at && is_same_file(&folder.join(&one.file), &folder.join(&other.file))
    };
    let first = |at: usize| (0..at).find(|before| is_same(&film.versions[*before], &film.versions[at])).unwrap_or(at);
    (0..film.versions.len()).map(first).collect()
}

/// Gives the files of the ones that it took out.
fn without_the_second_ones(film: &mut Film, firsts: &[usize]) -> Vec<String> {
    let mut kept: Vec<(usize, Version)> = Vec::new();
    let mut files = Vec::new();
    for (at, version) in std::mem::take(&mut film.versions).into_iter().enumerate() {
        match kept.iter_mut().find(|(first, _)| *first == firsts[at]) {
            None => kept.push((at, version)),
            Some((_, first)) => {
                // The one you answered last.
                if version.answered() > first.answered() {
                    (first.right_at, first.wrong_at) = (version.right_at, version.wrong_at);
                }
                files.push(version.file);
            }
        }
    }
    film.versions = kept.into_iter().map(|(_, version)| version).collect();
    files
}

#[cfg(test)]
mod tests {
    use chrono::Local;

    use super::*;
    use crate::film_frame::tests::film as mp4;
    use crate::films::{FilmAnswer, Moment, NewFilm};
    use crate::note::Note;

    /// A film with these versions, each made at the hour that's its letter.
    fn film(made: &str) -> (tempfile::TempDir, Store) {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().join("notes"));
        let video = folder.path().join("jump.mp4");
        let jump = |made: char| {
            fs::write(&video, mp4(&made.to_string())).unwrap();
            let video = video.display().to_string();
            NewFilm { title: "Jump".into(), look: "Does it slide?".into(), video, film: String::new() }
        };
        for one in made.chars() {
            store.add_film("Town", jump(one), Local::now()).unwrap();
        }
        let file = store.film("Town", "jump").unwrap().folder;
        let mut film = read(&file).unwrap();
        for (version, one) in film.versions.iter_mut().zip(made.chars()) {
            version.at = format!("2026-12-29T1{}:00:00+00:00", one as u32 - 'a' as u32);
        }
        write(&file, &film).unwrap();
        (folder, store)
    }

    fn note_on(store: &Store, version: usize) -> String {
        let moment = Moment { version, seconds: 2.0, ..Moment::default() };
        let film = Some(store.moment("Town", "jump", moment).unwrap());
        store.create("Town", &Note { text: "It slides".into(), film, ..Note::default() }, Local::now()).unwrap().id
    }

    #[test]
    fn versions_that_came_twice_are_there_once_with_what_you_said_about_them() {
        let (_folder, store) = film("ababc");
        let notes = [1, 3, 4, 5].map(|version| note_on(&store, version));
        store.answer_film("Town", "jump", 1, Some(FilmAnswer::Right)).unwrap();
        store.answer_film("Town", "jump", 3, Some(FilmAnswer::Wrong)).unwrap();
        store.answer_film("Town", "jump", 2, Some(FilmAnswer::Right)).unwrap();
        store.tidy_films();
        let film = store.film("Town", "jump").unwrap();
        let versions: Vec<_> =
            film.film.versions.iter().map(|it| (it.file.as_str(), it.answer().map(|it| it.0))).collect();
        let (right, wrong) = (Some(FilmAnswer::Right), Some(FilmAnswer::Wrong));
        assert_eq!(versions, [("1.mp4", wrong), ("2.mp4", right), ("5.mp4", None)]);
        assert_eq!(fs::read_dir(&film.folder).unwrap().count(), 4);
        let on = notes.map(|id| store.one("Town", &id).unwrap());
        assert_eq!(on.each_ref().map(|it| it.note.film.as_ref().unwrap().version), [1, 1, 2, 3]);
        assert!(fs::read_to_string(on[2].folder.join("note.md")).unwrap().contains("version 2, at 2.00 s"));
        // The next ones don't take the place of a file that's there.
        for made in ["d", "e", "f"] {
            let video = store.root().join("new.mp4");
            fs::write(&video, mp4(made)).unwrap();
            let video = video.display().to_string();
            let new = NewFilm { title: "Jump".into(), look: "Does it?".into(), video, film: String::new() };
            store.add_film("Town", new, Local::now()).unwrap();
        }
        let files = store.film("Town", "jump").unwrap().film.versions.into_iter().map(|it| it.file);
        assert_eq!(files.collect::<Vec<_>>(), ["1.mp4", "2.mp4", "5.mp4", "4.mp4", "6.mp4", "7.mp4"]);
    }

    #[test]
    fn an_older_version_that_was_sent_again_stays() {
        let (_folder, store) = film("ab");
        let folder = store.film("Town", "jump").unwrap().folder;
        let mut film = read(&folder).unwrap();
        fs::copy(folder.join("1.mp4"), folder.join("3.mp4")).unwrap();
        film.versions.push(Version { file: "3.mp4".into(), at: Local::now().to_rfc3339(), ..Version::default() });
        write(&folder, &film).unwrap();
        store.tidy_films();
        assert_eq!(store.film("Town", "jump").unwrap().film, film);
    }
}
