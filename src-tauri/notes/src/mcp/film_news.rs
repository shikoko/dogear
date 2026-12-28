//! The films that an AI waits for (waits.rs): it hears when the person says that one looks right.

use std::collections::BTreeMap;

use chrono::Local;

use super::waits;
use crate::error::{Error, Result};
use crate::films::ListedFilm;
use crate::store::Store;

/// What an AI knows about some films, by their names: which version looks right, and since when. Empty if it knows of none.
pub(super) type KnownFilms = BTreeMap<String, String>;

/// What the person says about the newest version now. Empty as long as they haven't said that it looks right.
pub(super) fn said(film: &ListedFilm) -> String {
    match film.film.versions.last() {
        Some(newest) if film.is_right() => format!("{}/{}", film.version(), newest.right_at),
        _ => String::new(),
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
pub(super) fn in_words(films: &[ListedFilm], known: &KnownFilms) -> String {
    let is_news = |film: &&ListedFilm| {
        let said = said(film);
        !said.is_empty() && known.get(&film.name) != Some(&said)
    };
    let news = films.iter().filter(is_news).map(|film| {
        format!(
            "The person says that the film `{}` (\"{}\"), version {}, looks right.\n\n",
            film.name,
            film.film.title,
            film.version()
        )
    });
    news.collect()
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
