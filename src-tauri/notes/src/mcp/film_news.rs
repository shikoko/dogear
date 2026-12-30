//! The films that an AI waits for (waits.rs): it hears when the person says that one looks right or needs changes.

use std::collections::BTreeMap;

use chrono::Local;

use super::pages::note_in_a_line;
use super::waits;
use crate::error::{Error, Result};
use crate::films::{FilmAnswer, ListedFilm};
use crate::note::Status;
use crate::store::{Listed, Store};
use crate::who::Who;

/// What an AI knows about some films, by their names: what the person said about which version, and
/// when. Empty if it knows of nothing.
pub(super) type KnownFilms = BTreeMap<String, String>;

/// What the person says about the newest version now. Empty as long as they aren't through with it.
fn said(film: &ListedFilm) -> String {
    match film.answer() {
        Some((FilmAnswer::Right, at)) => format!("{}/{at}", film.version()),
        Some((FilmAnswer::Wrong, at)) => format!("{}/wrong/{at}", film.version()),
        None => String::new(),
    }
}

/// The films an AI asked for.
pub(super) fn named(store: &Store, project: &str, names: &[String]) -> Result<Vec<ListedFilm>> {
    let mut all = store.films();
    all.retain(|it| it.project == project);
    let find = |name: &String| {
        let name = name.trim().trim_matches(['`', '"']);
        all.iter().find(|it| it.name.eq_ignore_ascii_case(name)).cloned().ok_or_else(|| {
            Error::said(format!(
                "There's no film \"{name}\" for {project}. `read_films` gives the names of the films there are."
            ))
        })
    };
    names.iter().map(find).collect()
}

/// What it has to hear about these films. Nothing if there's no news.
pub(super) fn in_words(store: &Store, films: &[ListedFilm], known: &KnownFilms) -> String {
    let is_news = |film: &&ListedFilm| {
        let said = said(film);
        !said.is_empty() && known.get(&film.name) != Some(&said)
    };
    let news: Vec<_> = films.iter().filter(is_news).collect();
    if news.is_empty() {
        return String::new();
    }
    let notes = store.list();
    let in_words = |film: &&ListedFilm| {
        let version = film.version();
        let which =
            format!("The person says that the film `{}` (\"{}\"), version {version},", film.name, film.film.title);
        if film.answer().is_some_and(|(answer, _)| answer == FilmAnswer::Right) {
            return format!("{which} looks right.\n\n");
        }
        let its = notes_on(film, version, &notes);
        let who = store.who(&film.project);
        if its.is_empty() {
            let older = older_in_lines(film, &notes, &who);
            return if older.is_empty() {
                format!("{which} needs changes. They have no note on it, so ask them what's wrong.\n\n")
            } else {
                format!(
                    "{which} needs changes. They made no new note, so it's what they said about the older ones:{older}\n\n"
                )
            };
        }
        let its = in_lines(&its, "At", &who);
        format!(
            "{which} needs changes. What's wrong, in their notes on it:{its}\n\n`read_note` gives all of one, with the picture.\n\n"
        )
    };
    news.iter().map(in_words).collect()
}

/// The person's notes on this version of a film, in the order of the film.
pub(super) fn notes_on<'a>(film: &ListedFilm, version: usize, notes: &'a [Listed]) -> Vec<&'a Listed> {
    let on_it = |it: &&Listed| {
        let its = it.note.film.as_ref();
        it.project == film.project && its.is_some_and(|its| its.name == film.name && its.version == version)
    };
    let mut its: Vec<_> = notes.iter().filter(on_it).collect();
    let seconds = |it: &Listed| it.note.film.as_ref().map_or(0.0, |its| its.seconds);
    its.sort_by(|one, other| seconds(one).total_cmp(&seconds(other)));
    its
}

/// The notes on the versions before the newest one that aren't fixed, the newest version first.
fn older_in_lines(film: &ListedFilm, notes: &[Listed], who: &Who) -> String {
    let of = |version: usize| {
        let mut its = notes_on(film, version, notes);
        its.retain(|it| it.note.status != Status::Fixed);
        in_lines(&its, &format!("Version {version}, at"), who)
    };
    (1..film.version()).rev().map(of).collect()
}

/// Each with its moment, on a line of its own. `at` is what the line begins with.
pub(super) fn in_lines(notes: &[&Listed], at: &str, who: &Who) -> String {
    let line = |it: &&Listed| {
        let when = it.note.film.as_ref().map(|its| its.when()).unwrap_or_default();
        format!("\n- {at} {when}, {}", note_in_a_line(it, who))
    };
    notes.iter().map(line).collect()
}

pub(super) fn tell(films: &[ListedFilm], known: &mut KnownFilms) {
    known.extend(films.iter().map(|film| (film.name.clone(), said(film))));
}

/// It has read all about these, so no wait has to end for that.
pub(super) fn have_been_read(store: &Store, project: &str, films: &[ListedFilm]) -> Result<()> {
    waits::change(store, Local::now(), |all| {
        tell(films, all.films.entry(project.into()).or_default());
        for known in all.live(project).filter_map(|wait| wait.films.as_mut()) {
            for film in films.iter().filter(|film| known.contains_key(&film.name)).cloned().collect::<Vec<_>>() {
                tell(&[film], known);
            }
        }
    })
}
