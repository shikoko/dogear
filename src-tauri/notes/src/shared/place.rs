//! What a file of a shared project is, by its path in the project's folder. The paths come from other computers, so this
//! only knows the ones that Dogear makes, and anything else stays where it is.

use std::path::Path;

use crate::cases;
use crate::names::is_safe;
use crate::plan_pictures::PICTURES;
use crate::plans::GUIDE;
use crate::runs::RUNS;
use crate::test_run::{ABOUT, RUN};
use crate::wiki::{self, FOLDER};

const FILES: [&str; 9] = ["png", "jpg", "jpeg", "webp", "gif", "mp4", "webm", "txt", "log"];
/// The pictures from a video are in a folder of their own in the note's.
const FRAMES: &str = "frames";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place<'a> {
    /// A note's words, and each of its files.
    Note(&'a str),
    NoteFile(&'a str, &'a str),
    /// A test plan as its agent wrote it, your answers, how its commands went, and what you said before it changed.
    Plan(&'a str),
    Answers(&'a str),
    Runs(&'a str),
    Earlier(&'a str, u32),
    /// A picture you added to one of its steps.
    PlanPicture(&'a str, &'a str),
    /// What happened when Dogear did its steps by itself, and each film, picture and log of that.
    TestRun(&'a str),
    RunFile(&'a str, &'a str),
    /// What there is to know about a preview film, and each of its versions.
    Film(&'a str),
    FilmFile(&'a str, &'a str),
    /// A page of the wiki as its agent wrote it, what Dogear knows about it, and its pictures.
    Page(&'a str),
    AboutPage(&'a str),
    PagePicture(&'a str, &'a str),
    /// A test case as its agent wrote it, and what Dogear knows about it.
    Case(&'a str),
    AboutCase(&'a str),
}

impl<'a> Place<'a> {
    /// None for a path that Dogear doesn't have, or that only a newer one knows.
    pub fn of(path: &'a str) -> Option<Self> {
        let parts: Vec<_> = path.split('/').collect();
        if !parts.iter().all(|part| is_safe(part)) {
            return None;
        }
        let place = match parts[..] {
            ["plans", file] => match file.rsplit_once('.')? {
                (name, "md") => Self::Plan(name),
                (name, "json") => Self::Answers(name),
                _ => return None,
            },
            ["plans", folder, file] => match folder.rsplit_once('.')? {
                (name, "printed") if file == RUNS => Self::Runs(name),
                (name, "earlier") => {
                    let number = file.strip_suffix(".md")?.parse().ok()?;
                    // Not "+1.md" or "01.md", which would be the same.
                    if format!("{number}.md") != file {
                        return None;
                    }
                    Self::Earlier(name, number)
                }
                (name, PICTURES) if is_file(file) => Self::PlanPicture(name, file),
                (name, RUN) if file == ABOUT => Self::TestRun(name),
                (name, RUN) if is_file(file) => Self::RunFile(name, file),
                _ => return None,
            },
            ["films", name, "film.json"] => Self::Film(name),
            ["films", name, file] if is_file(file) => Self::FilmFile(name, file),
            [FOLDER, file] => match file.rsplit_once('.')? {
                (name, "md") => Self::Page(name),
                (name, "json") => Self::AboutPage(name),
                _ => return None,
            },
            [FOLDER, folder, file] if is_file(file) => match folder.rsplit_once('.')? {
                (name, wiki::PICTURES) => Self::PagePicture(name, file),
                _ => return None,
            },
            [cases::FOLDER, file] => match file.rsplit_once('.')? {
                (name, "md") => Self::Case(name),
                (name, "json") => Self::AboutCase(name),
                _ => return None,
            },
            [id, "note.json"] if !is_taken(id) => Self::Note(id),
            [id, file] if !is_taken(id) && is_file(file) => Self::NoteFile(id, file),
            [id, FRAMES, file] if !is_taken(id) && is_file(file) => Self::NoteFile(id, &path[id.len() + 1..]),
            _ => return None,
        };
        let is_guide = path.starts_with("plans/") && place.name() == GUIDE;
        (!is_guide && is_safe(place.name())).then_some(place)
    }

    /// The words that this belongs to: a file goes when those don't name it any more.
    pub fn words(self) -> Self {
        match self {
            Self::NoteFile(id, _) => Self::Note(id),
            Self::FilmFile(name, _) => Self::Film(name),
            Self::Runs(name) => Self::Plan(name),
            Self::PlanPicture(name, _) => Self::Answers(name),
            Self::RunFile(name, _) => Self::TestRun(name),
            Self::PagePicture(name, _) => Self::Page(name),
            other => other,
        }
    }

    /// It's a picture, a video or a log, and not words that Dogear reads.
    pub fn is_file(self) -> bool {
        matches!(
            self,
            Self::NoteFile(..) | Self::PlanPicture(..) | Self::RunFile(..) | Self::FilmFile(..) | Self::PagePicture(..)
        )
    }

    /// The path that it's from.
    pub fn path(self) -> String {
        match self {
            Self::Note(id) => format!("{id}/note.json"),
            Self::NoteFile(id, file) => format!("{id}/{file}"),
            Self::Plan(name) => format!("plans/{name}.md"),
            Self::Answers(name) => format!("plans/{name}.json"),
            Self::Runs(name) => format!("plans/{name}.printed/{RUNS}"),
            Self::Earlier(name, number) => format!("plans/{name}.earlier/{number}.md"),
            Self::PlanPicture(name, file) => format!("plans/{name}.{PICTURES}/{file}"),
            Self::TestRun(name) => format!("plans/{name}.{RUN}/{ABOUT}"),
            Self::RunFile(name, file) => format!("plans/{name}.{RUN}/{file}"),
            Self::Film(name) => format!("films/{name}/film.json"),
            Self::FilmFile(name, file) => format!("films/{name}/{file}"),
            Self::Page(name) => format!("{FOLDER}/{name}.md"),
            Self::AboutPage(name) => format!("{FOLDER}/{name}.json"),
            Self::PagePicture(name, file) => format!("{FOLDER}/{name}.{}/{file}", wiki::PICTURES),
            Self::Case(name) => format!("{}/{name}.md", cases::FOLDER),
            Self::AboutCase(name) => format!("{}/{name}.json", cases::FOLDER),
        }
    }

    /// The note's, the plan's, the film's, the page's or the test case's.
    pub fn name(&self) -> &'a str {
        match self {
            Self::Note(name) | Self::NoteFile(name, _) | Self::Film(name) | Self::FilmFile(name, _) => name,
            Self::Plan(name) | Self::Answers(name) | Self::Runs(name) => name,
            Self::Earlier(name, _) | Self::PlanPicture(name, _) => name,
            Self::TestRun(name) | Self::RunFile(name, _) => name,
            Self::Page(name) | Self::AboutPage(name) | Self::PagePicture(name, _) => name,
            Self::Case(name) | Self::AboutCase(name) => name,
        }
    }
}

/// For Windows, "Plans" is the same folder as "plans".
fn is_taken(id: &str) -> bool {
    ["plans", "films", FOLDER, cases::FOLDER].iter().any(|name| id.eq_ignore_ascii_case(name))
}

/// A picture, a video or a log, and nothing that could run.
fn is_file(name: &str) -> bool {
    let ending = Path::new(name).extension().and_then(|ending| ending.to_str()).unwrap_or_default();
    FILES.iter().any(|known| ending.eq_ignore_ascii_case(known))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_that_dogear_makes_has_a_place() {
        let id = "2026-12-24 184210 the-door";
        for (path, place) in [
            (format!("{id}/note.json"), Place::Note(id)),
            (format!("{id}/picture.png"), Place::NoteFile(id, "picture.png")),
            (format!("{id}/frames/01.jpg"), Place::NoteFile(id, "frames/01.jpg")),
            ("plans/v1.2.md".into(), Place::Plan("v1.2")),
            ("plans/v1.2.json".into(), Place::Answers("v1.2")),
            ("plans/v1.2.printed/runs.json".into(), Place::Runs("v1.2")),
            ("plans/v1.2.earlier/12.md".into(), Place::Earlier("v1.2", 12)),
            ("plans/v1.2.pictures/a.png".into(), Place::PlanPicture("v1.2", "a.png")),
            ("plans/v1.2.run/run.json".into(), Place::TestRun("v1.2")),
            ("plans/v1.2.run/a.mp4".into(), Place::RunFile("v1.2", "a.mp4")),
            ("films/the-dog/film.json".into(), Place::Film("the-dog")),
            ("films/the-dog/2.mp4".into(), Place::FilmFile("the-dog", "2.mp4")),
            ("pages/old-mill.md".into(), Place::Page("old-mill")),
            ("pages/old-mill.json".into(), Place::AboutPage("old-mill")),
            ("pages/old-mill.pictures/a.png".into(), Place::PagePicture("old-mill", "a.png")),
            ("cases/buy-a-loaf.md".into(), Place::Case("buy-a-loaf")),
            ("cases/buy-a-loaf.json".into(), Place::AboutCase("buy-a-loaf")),
        ] {
            assert_eq!(Place::of(&path), Some(place), "{path}");
            assert_eq!(place.path(), path);
        }
    }

    #[test]
    fn nothing_else_has_one() {
        for path in [
            "note.json",
            "../Other/note.json",
            "a/../../note.json",
            "a/note.md",
            "a/fix.exe",
            "a/fix.html",
            "a/frames/x/01.jpg",
            "a/other/01.jpg",
            "Plans/note.json",
            "Films/a.png",
            "plans/how-to-write-one.md",
            "plans/how-to-write-one.json",
            "plans/a.printed/2.txt",
            "plans/a.earlier/02.md",
            "plans/a.earlier/+2.md",
            "plans/a.earlier/x.md",
            "plans/a.pictures/x.exe",
            "plans/how-to-write-one.pictures/x.png",
            "plans/how-to-write-one.run/run.json",
            "plans/a.run/x.json",
            "plans/a..md",
            "plans/.md",
            "plans/con.md",
            "films/a.json",
            "pages/.seen.json",
            "pages/a.png",
            "pages/a.pictures/x.exe",
            "Pages/note.json",
            "Cases/note.json",
            "cases/a.png",
            ".shared/note.json",
            r"a\..\b/note.json",
            "/a/note.json",
            "",
        ] {
            assert_eq!(Place::of(path), None, "{path}");
        }
    }
}
