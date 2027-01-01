//! What there is of a shared project here, for everyone who's in it. It's more than what an AI in the cloud gets: the films
//! themselves, and the words of fixed notes, so that a note is fixed for the others too instead of only gone.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use dogear_notes::note::Status;
use dogear_notes::shared::place::Place;
use dogear_notes::shared::words;
use dogear_notes::store::Store;

use super::seen::Seen;
use crate::Result;
use crate::what::{Item, What, about, file, note_file};

/// What's changed as one: a note never has a picture's name without the picture.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Whose {
    /// A plan's text, which can still change while someone's on it.
    Plan(String),
    Answers(String),
    Run(String),
    Film(String),
    Page(String),
    Case(String),
    Note(String),
}

impl Whose {
    pub fn of(place: Place) -> Self {
        let name = place.name().to_string();
        match place {
            Place::Note(_) | Place::NoteFile(..) => Self::Note(name),
            Place::Plan(_) | Place::Earlier(..) => Self::Plan(name),
            Place::Answers(_) | Place::Runs(_) | Place::PlanPicture(..) => Self::Answers(name),
            Place::TestRun(_) | Place::RunFile(..) => Self::Run(name),
            Place::Film(_) | Place::FilmFile(..) => Self::Film(name),
            Place::Page(_) | Place::AboutPage(_) | Place::PagePicture(..) => Self::Page(name),
            Place::Case(_) | Place::AboutCase(_) => Self::Case(name),
        }
    }
}

pub(super) struct Bundle {
    pub whose: Whose,
    /// With paths in the project's folder. The files come before the words.
    pub items: Vec<Item>,
    /// Files that its words name, and that aren't here.
    pub missing: Vec<String>,
}

/// The small picture for an AI is made from another one.
pub(super) fn made_from(path: &str) -> Option<&str> {
    path.strip_suffix(".small.jpg")
}

/// Everything, with the newest notes first. The second part is what's here and can't be read now, so nobody can say
/// whether it's different.
pub(super) fn bundles(store: &Store, project: &str, seen: &Seen) -> Result<(Vec<Bundle>, Vec<Whose>)> {
    let (mut all, mut unreadable) = (Vec::new(), Vec::new());
    for plan in store.plans().into_iter().filter(|plan| plan.project == project) {
        let name = &plan.name;
        let place = |place| words(&store.place(project, place));
        let mut items: Vec<_> = store
            .earlier(project, name)
            .into_iter()
            .map(|it| Item::words(Place::Earlier(name, it.number).path(), it.text))
            .collect();
        items.extend(place(Place::Plan(name))?.map(|text| Item::words(Place::Plan(name).path(), text)));
        all.push(Bundle { whose: Whose::Plan(name.clone()), items, missing: Vec::new() });
        let path = Place::Runs(name).path();
        let runs = store.runs_to_share(project, name, seen.words(&path).as_deref())?;
        let mut items: Vec<_> = runs.map(|runs| Item::words(path, runs)).into_iter().collect();
        let whose = Whose::Answers(name.clone());
        let Ok((folder, pictures)) = store.pictures_to_send(&plan) else {
            unreadable.push(whose);
            continue;
        };
        let mut missing = Vec::new();
        for picture in &pictures {
            let path = Place::PlanPicture(name, picture).path();
            match file(&folder, path.rsplit_once('/').map_or("", |(folder, _)| folder), picture, true) {
                Some(its) => items.extend(its),
                None => missing.push(path),
            }
        }
        items.extend(place(Place::Answers(name))?.map(|text| Item::words(Place::Answers(name).path(), text)));
        all.push(Bundle { whose, items, missing });
        let (run, whose) = (place(Place::TestRun(name))?, Whose::Run(name.clone()));
        match (run, &plan.run) {
            (None, _) => {}
            (Some(_), None) => unreadable.push(whose),
            (Some(text), Some(run)) => {
                let path = |file: &str| Place::RunFile(name, file).path();
                let (mut items, mut missing) = (Vec::new(), Vec::new());
                for film in store.run_files_to_send(&plan) {
                    match about(&run.folder.join(&film)) {
                        Some((size, stamp)) => {
                            let what = What::File(run.folder.join(&film));
                            items.push(Item { path: path(&film), stamp, size, what });
                        }
                        None => missing.push(path(&film)),
                    }
                }
                items.push(Item::words(Place::TestRun(name).path(), text));
                all.push(Bundle { whose, items, missing });
            }
        }
    }
    for listed in store.list().into_iter().filter(|listed| listed.project == project) {
        let (id, whose) = (&listed.id, Whose::Note(listed.id.clone()));
        let Some(text) = words(&listed.folder.join("note.json"))?.filter(|_| listed.unreadable.is_empty()) else {
            unreadable.push(whose);
            continue;
        };
        let (mut items, mut missing) = (Vec::new(), Vec::new());
        // The files of a fixed note only take room. Whoever has them keeps them for a while.
        if listed.note.status != Status::Fixed {
            for name in listed.note.files_to_share() {
                match note_file(&listed, id, name) {
                    Some(its) => items.extend(its),
                    None => missing.push(Place::NoteFile(id, name).path()),
                }
            }
        }
        items.push(Item::words(Place::Note(id).path(), text));
        all.push(Bundle { whose, items, missing });
    }
    // After the notes: an AI hears when you're through with a film, and what your notes say is wrong with it.
    for film in store.films().into_iter().filter(|film| film.project == project) {
        let whose = Whose::Film(film.name.clone());
        let path = |file: &str| Place::FilmFile(&film.name, file).path();
        let Some(text) = words(&film.folder.join("film.json"))?.filter(|_| film.unreadable.is_empty()) else {
            unreadable.push(whose);
            continue;
        };
        let (mut items, mut missing) = (Vec::new(), Vec::new());
        for name in film.film.versions.iter().map(|version| &version.file) {
            let file = film.folder.join(name);
            match about(&file).filter(|_| Place::of(&path(name)).is_some()) {
                Some((size, stamp)) => items.push(Item { path: path(name), stamp, size, what: What::File(file) }),
                None => missing.push(path(name)),
            }
        }
        items.push(Item::words(path("film.json"), text));
        all.push(Bundle { whose, items, missing });
    }
    for page in store.pages_of(project) {
        let (name, whose) = (&page.page.name, Whose::Page(page.page.name.clone()));
        let text = words(&store.place(project, Place::Page(name)))?.filter(|_| page.unreadable.is_empty());
        let (Some(text), Some(about)) = (text, words(&store.place(project, Place::AboutPage(name)))?) else {
            unreadable.push(whose);
            continue;
        };
        let (mut items, mut missing) = (Vec::new(), Vec::new());
        for picture in &page.page.pictures {
            let path = Place::PagePicture(name, &picture.file).path();
            let at = path.rsplit_once('/').map_or("", |(folder, _)| folder);
            match file(&page.pictures_in, at, &picture.file, false) {
                Some(its) => items.extend(its),
                None => missing.push(path),
            }
        }
        items.push(Item::words(Place::AboutPage(name).path(), about));
        items.push(Item::words(Place::Page(name).path(), text));
        all.push(Bundle { whose, items, missing });
    }
    for case in store.cases_of(project) {
        let (name, whose) = (&case.name, Whose::Case(case.name.clone()));
        let text = words(&store.place(project, Place::Case(name)))?.filter(|_| case.unreadable.is_empty());
        let (Some(text), Some(about)) = (text, words(&store.place(project, Place::AboutCase(name)))?) else {
            unreadable.push(whose);
            continue;
        };
        let items = [(Place::AboutCase(name), about), (Place::Case(name), text)];
        let items = items.into_iter().map(|(place, words)| Item::words(place.path(), words)).collect();
        all.push(Bundle { whose, items, missing: Vec::new() });
    }
    // A name that no other PC would take.
    all.iter_mut().for_each(|bundle| bundle.items.retain(|item| Place::of(&item.path).is_some()));
    Ok((all, unreadable))
}

/// It was deleted, and isn't only out of reach for a moment.
pub(super) fn is_deleted(file: &Path) -> bool {
    fs::symlink_metadata(file).is_err_and(|problem| problem.kind() == ErrorKind::NotFound)
}
