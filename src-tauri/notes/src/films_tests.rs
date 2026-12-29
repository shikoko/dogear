use super::*;
use crate::film_frame::tests::film as mp4;
use crate::note::Note;

fn store() -> (tempfile::TempDir, Store) {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::new(folder.path().join("notes"));
    fs::create_dir_all(store.root().join("Town")).unwrap();
    (folder, store)
}

/// The dog's jump, as it was made this time.
fn jump(folder: &tempfile::TempDir, made: &str) -> NewFilm {
    let video = folder.path().join("jump.mp4");
    fs::write(&video, mp4(made)).unwrap();
    let (title, look) = ("The dog jumps off\na wall".into(), "Do the paws stay on the ground?".into());
    NewFilm { title, look, video: video.display().to_string(), film: String::new() }
}

#[test]
fn a_newer_version_keeps_the_older_one() {
    let (folder, store) = store();
    let sent = store.add_film("Town", jump(&folder, "first"), Local::now()).unwrap();
    assert_eq!((sent.film.name.as_str(), sent.film.version(), sent.same), ("the-dog-jumps-off-a-wall", 1, false));
    assert_eq!(sent.film.film.title, "The dog jumps off a wall");
    assert!((sent.film.film.versions[0].frame - 1.0 / 24.0).abs() < 1e-9);
    store.answer_film("Town", &sent.film.name, 1, Some(FilmAnswer::Right)).unwrap();
    assert!(store.film("Town", &sent.film.name).unwrap().answer().is_some());

    let again = store.add_film("Town", jump(&folder, "second"), Local::now()).unwrap();
    assert_eq!((again.film.name, again.film.film.versions.len(), again.same), (sent.film.name.clone(), 2, false));
    let film = store.film("Town", &sent.film.name).unwrap();
    assert!(!film.answer().is_some() && !film.film.versions[0].right_at.is_empty(), "you haven't seen the new one");
    assert_eq!(fs::read(film.folder.join("1.mp4")).unwrap(), mp4("first"));
    assert_eq!(fs::read(film.folder.join("2.mp4")).unwrap(), mp4("second"));
    // Nothing else is left.
    assert_eq!(fs::read_dir(film.folder).unwrap().count(), 3);
    assert_eq!(fs::read_dir(store.root().join("Town/films")).unwrap().count(), 1);
    assert!(store.list().is_empty() && store.plans().is_empty());
}

#[test]
fn the_same_film_again_is_the_same_version() {
    let (folder, store) = store();
    let name = store.add_film("Town", jump(&folder, "first"), Local::now()).unwrap().film.name;
    store.answer_film("Town", &name, 1, Some(FilmAnswer::Right)).unwrap();
    let look = "Look at the tail".to_string();
    let sent = store.add_film("Town", NewFilm { look, ..jump(&folder, "first") }, Local::now()).unwrap();
    assert!(sent.same && sent.film.answer().is_some());
    assert_eq!((sent.film.version(), sent.film.film.versions[0].look.as_str()), (1, "Look at the tail"));
}

#[test]
fn you_say_one_thing_about_a_version_and_can_take_it_back() {
    let (folder, store) = store();
    let name = store.add_film("Town", jump(&folder, "first"), Local::now()).unwrap().film.name;
    let said = |answer| {
        store.answer_film("Town", &name, 1, answer).unwrap();
        store.film("Town", &name).unwrap().answer().map(|(answer, _)| answer)
    };
    for answer in [Some(FilmAnswer::Right), Some(FilmAnswer::Wrong), Some(FilmAnswer::Right), None] {
        assert_eq!(said(answer), answer);
    }
    assert!(store.answer_film("Town", &name, 2, Some(FilmAnswer::Right)).is_err());
    // Two people can each say something else at once. What's wrong isn't lost then.
    let both = Version { right_at: "2".into(), wrong_at: "1".into(), ..Version::default() };
    assert_eq!(both.answer(), Some((FilmAnswer::Wrong, "1")));
}

#[test]
fn a_film_is_found_by_its_name_and_others_get_their_own() {
    let (folder, store) = store();
    let sit = |title: &str| NewFilm { title: title.into(), ..jump(&folder, title) };
    // As far as its folder's name goes, they're the same.
    let first = store.add_film("Town", sit("The dog sits down on the bench"), Local::now()).unwrap().film;
    let second = store.add_film("Town", sit("The dog sits down on the grass"), Local::now()).unwrap().film;
    assert_ne!(first.name, second.name);
    let named = NewFilm { film: format!("`{}`", first.name), ..sit("The dog sits") };
    let newer = store.add_film("Town", named, Local::now()).unwrap().film;
    assert_eq!(
        (newer.name.as_str(), newer.version(), newer.film.title.as_str()),
        (first.name.as_str(), 2, "The dog sits")
    );
    let films = store.films();
    assert_eq!(films.iter().map(|it| it.name.as_str()).collect::<Vec<_>>(), [&first.name, &second.name]);
    let missing = store.add_film("Town", NewFilm { film: "cat".into(), ..sit("The cat") }, Local::now());
    let said = missing.err().unwrap().to_string();
    assert!(said.contains("no film called \"cat\"") && said.contains(&format!("`{}`", second.name)), "{said}");
}

#[test]
fn something_missing_or_a_film_that_wont_play_saves_nothing() {
    let (folder, store) = store();
    let said = |new: NewFilm| store.add_film("Town", new, Local::now()).err().unwrap().to_string();
    assert!(said(NewFilm { title: " ".into(), ..jump(&folder, "a") }).contains("`title`"));
    assert!(said(NewFilm { look: String::new(), ..jump(&folder, "a") }).contains("`look`"));
    assert!(said(NewFilm { video: String::new(), ..jump(&folder, "a") }).contains("`video`"));
    let words = folder.path().join("words.mp4");
    fs::write(&words, "my passwords").unwrap();
    assert!(said(NewFilm { video: words.display().to_string(), ..jump(&folder, "a") }).contains("isn't an MP4"));
    assert!(store.films().is_empty());
}

#[test]
fn a_note_has_the_moment_and_the_notebook_notices_films() {
    let (folder, store) = store();
    let empty = store.stamp();
    let film = store.add_film("Town", jump(&folder, "first"), Local::now()).unwrap().film;
    assert_ne!(empty, store.stamp());
    let at = |version| Moment { version, seconds: 2.0, frame: 49, ..Moment::default() };
    assert!(store.moment("Town", &film.name, at(2)).is_err() && store.moment("Town", &film.name, at(0)).is_err());
    let moment = store.moment("Town", &film.name, at(1)).unwrap();
    let note = Note { text: "Too deep".into(), film: Some(moment.clone()), ..Note::default() };
    let made = store.create("Town", &note, Local::now()).unwrap();
    assert_eq!(store.one("Town", &made.id).unwrap().note.film, Some(moment));
    // Written by hand, it can be anything.
    fs::write(made.folder.join("note.json"), r#"{ "text": "Too deep", "film": "the jump" }"#).unwrap();
    let read = store.one("Town", &made.id).unwrap();
    assert_eq!((read.note.film, read.unreadable.as_str()), (None, ""));
}

#[test]
fn only_films_can_be_reached_and_a_broken_one_says_so() {
    let (folder, store) = store();
    let film = store.add_film("Town", jump(&folder, "first"), Local::now()).unwrap().film;
    for (project, name) in [("..", "Town"), ("Town", ".."), ("Town", "../films"), ("", ""), ("Town", "missing")] {
        assert!(store.film(project, name).is_err() && store.film_folder(project, name).is_err(), "{project}/{name}");
    }
    fs::write(film.folder.join(FILE), "{").unwrap();
    let broken = store.films().remove(0);
    assert!(!broken.unreadable.is_empty() && broken.film.title == film.name);
}
