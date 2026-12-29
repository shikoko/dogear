//! What the notebook does with the preview films an AI sent: making a note on a moment of it, and saying that it
//! looks right or needs changes. The films themselves are in films.rs.

use chrono::Local;
use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_opener::OpenerExt;

use crate::error::{Error, Result};
use crate::films::{FilmAnswer, ListedFilm, Moment};
use crate::marks::{Mark, Still};
use crate::note::Note;
use crate::save::{self, Kept};
use crate::state::{CHANGED, Dogear};
use crate::store::Store;
use crate::turns::lock;

const NO_PICTURE: &str = "The film's picture at this moment couldn't be saved.";

#[tauri::command(async)]
pub fn films(dogear: State<'_, Dogear>) -> Vec<ListedFilm> {
    dogear.store.films()
}

#[tauri::command(async)]
pub fn answer_film(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    version: usize,
    answer: Option<FilmAnswer>,
) -> Result<()> {
    dogear.store.answer_film(&project, &name, version, answer)?;
    changed(&app)
}

/// Holds on to the film's picture, a PNG, that the note you begin to write is about.
#[tauri::command(async)]
pub fn keep_film_frame(dogear: State<'_, Dogear>, request: Request<'_>) -> Result<()> {
    let InvokeBody::Raw(png) = request.body() else { return Err(Error::said(NO_PICTURE)) };
    let picture = image::load_from_memory(png)?.into_rgba8();
    let (width, height) = picture.dimensions();
    *lock(&dogear.film_frame) = Some(Still { width, height, rgba: picture.into_raw() });
    Ok(())
}

/// `picture` if `keep_film_frame` has the one for this note.
#[tauri::command(async)]
#[expect(clippy::too_many_arguments, reason = "the page gives them by name")]
pub fn note_on_film(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    moment: Moment,
    text: String,
    marks: Vec<Mark>,
    picture: bool,
) -> Result<()> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Error::said("Type what's wrong first."));
    }
    let moment = dogear.store.moment(&project, &name, moment)?;
    let _saving = dogear.saving.start();
    let still = lock(&dogear.film_frame).take().filter(|_| picture);
    save_note(&dogear.store, &project, moment, text, marks, still)?;
    changed(&app)
}

#[tauri::command(async)]
pub fn delete_film(app: AppHandle, dogear: State<'_, Dogear>, project: String, name: String) -> Result<()> {
    dogear.store.bin_film(&project, &name)?;
    changed(&app)
}

#[tauri::command(async)]
pub fn open_film_folder(app: AppHandle, dogear: State<'_, Dogear>, project: String, name: String) -> Result<()> {
    let folder = dogear.store.film_folder(&project, &name)?;
    app.opener()
        .open_path(folder.to_string_lossy(), None::<&str>)
        .map_err(|problem| Error::said(format!("The folder couldn't be opened: {problem}")))
}

/// The words first. Once they're safe nothing here is an error, or you'd save them again.
fn save_note(
    store: &Store,
    project: &str,
    moment: Moment,
    text: &str,
    marks: Vec<Mark>,
    still: Option<Still>,
) -> Result<()> {
    let now = Local::now();
    let mut note =
        Note { text: text.into(), at: now.to_rfc3339(), film: Some(moment), saving: true, ..Note::default() };
    if still.is_some() {
        note.marks = marks.into_iter().map(Mark::tidy).collect();
    } else {
        note.problem = NO_PICTURE.into();
    }
    let made = store.create(project, &note, now)?;
    let _ = save::at_once(store, &made, &Kept { still, ..Kept::default() });
    let _ = store.change(&made.project, &made.id, |note| note.saving = false);
    Ok(())
}

fn changed(app: &AppHandle) -> Result<()> {
    app.emit(CHANGED, ())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marks::Shape;

    fn store() -> (tempfile::TempDir, Store) {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        (folder, store)
    }

    fn moment() -> Moment {
        Moment { name: "the-dog-jumps".into(), title: "The dog jumps".into(), version: 2, seconds: 2.0, frame: 49 }
    }

    #[test]
    fn a_note_on_a_film_has_its_picture_and_what_you_drew() {
        let (_folder, store) = store();
        let marks = vec![Mark { shape: Shape::Circle, from: (0.25, 0.25), to: (0.75, 0.75) }];
        let still = Still { width: 320, height: 200, rgba: [0u8, 0, 0, 255].repeat(320 * 200) };
        save_note(&store, "Town", moment(), "The paws slide", marks.clone(), Some(still)).unwrap();
        let made = store.list().remove(0);
        assert_eq!((made.note.film, made.note.marks, made.note.saving), (Some(moment()), marks, false));
        for name in [made.note.picture, made.note.marked_picture, made.note.thumbnail] {
            assert!(!name.is_empty() && made.folder.join(name).is_file());
        }
        let page = std::fs::read_to_string(made.folder.join("note.md")).unwrap();
        assert!(page.contains("version 2, at 2.00 s, frame 49") && page.contains("marked.png"), "{page}");
    }

    #[test]
    fn a_note_without_its_picture_is_saved_and_says_so() {
        let (_folder, store) = store();
        let marks = vec![Mark { shape: Shape::Arrow, from: (0.0, 0.0), to: (1.0, 1.0) }];
        save_note(&store, "Town", moment(), "The paws slide", marks, None).unwrap();
        let note = store.list().remove(0).note;
        assert_eq!((note.text.as_str(), note.problem.as_str(), note.saving), ("The paws slide", NO_PICTURE, false));
        assert!(note.marks.is_empty(), "there's nothing they'd be on");
    }
}
