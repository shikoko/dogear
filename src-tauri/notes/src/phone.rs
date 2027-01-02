//! What an iPhone that you let in sees of a project in the cloud copy, and what you do there. The server lets the phone in and
//! gives it the pictures and videos (cloud/src/phone.ts beside src-tauri). This reads the notes, the test plans, the wiki and
//! the test cases for it, as the notebook does, and changes the notes. As with an AI, what you did is done here again later
//! (done.rs). An answer is only taken if the note still says what you saw.

use std::path::{Path, PathBuf};

use chrono::{DateTime, FixedOffset, Local, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::after::{self, Kind};
use crate::cases::ListedCase;
use crate::done::{Done, Seen};
use crate::draft::Draft;
use crate::error::{Error, Result};
use crate::note::{Note, Status};
use crate::plans::ListedPlan;
use crate::store::{Listed, Store, change_in, name_of, read, write_page};
use crate::who::note_not_taken;
use crate::wiki::ListedPage;

/// Until the picture comes, if there's one.
const NO_PICTURE: &str = "You wrote this on your iPhone, so there's no image or video.";
const CHANGED: &str = "That note has changed since. Look at it again first.";
/// A phone's clock can be a little off.
const ABOUT_NOW: TimeDelta = TimeDelta::hours(24);
/// A note that's longer was pasted by accident, and Cloudflare keeps 2 MB in a row.
const LONGEST: usize = 20_000;

/// What the phone asks about one project.
#[derive(Debug, Deserialize)]
pub struct Asked {
    pub project: String,
    #[serde(flatten)]
    pub what: What,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "what", rename_all = "kebab-case")]
pub enum What {
    /// Everything there is to see.
    Look,
    /// You say that a note is fixed. `fix` is what the AI said then.
    Fixed { id: String, fix: String },
    /// It isn't, and why.
    StillWrong { id: String, fix: String, text: String },
    /// You take either of them back, so that the note is there to check again.
    TakeBack { id: String },
    /// A new note. `at` is the phone's own time, as RFC 3339 has it.
    Note { text: String, at: String },
    /// A picture for one that you made without. It's sent already, under this name.
    Picture { id: String, sent: String },
    /// You opened a page of the wiki.
    Page { name: String },
}

/// It was made on a phone, so it says nothing of an app.
pub(crate) fn is_from_one(note: &Note) -> bool {
    let has_its_picture = note.picture == Kind::Picture("jpg").name_of_yours();
    note.app.is_empty() && (has_its_picture || note.picture.is_empty() && note.problem == NO_PICTURE)
}

/// The same as what an AI gets (mcp/cloud.rs), for the server.
#[derive(Debug, Serialize)]
pub struct Said {
    /// It has a `problem`, in words, if it can't be done.
    pub answer: Value,
    pub done: Vec<Done>,
}

/// What the phone shows.
#[derive(Serialize)]
struct Look {
    notes: Vec<Listed>,
    plans: Vec<ListedPlan>,
    pages: Vec<ListedPage>,
    cases: Vec<ListedCase>,
}

/// Answers it. `root` only has the files of this one project.
pub fn answer(root: PathBuf, asked: Asked) -> Result<Said> {
    let store = Store::new(root);
    match store.ask_from_a_phone(asked) {
        Ok((answer, done)) => Ok(Said { answer, done: done.into_iter().collect() }),
        Err(Error::Said(problem)) => Ok(Said { answer: json!({ "problem": problem }), done: Vec::new() }),
        Err(problem) => Err(problem),
    }
}

fn typed(text: &str) -> Result<String> {
    match text.trim() {
        "" => Err(Error::said("Type something first.")),
        text if text.len() > LONGEST => Err(Error::said("That's too long for a note. Make it shorter.")),
        text => Ok(text.to_string()),
    }
}

impl Store {
    fn ask_from_a_phone(&self, Asked { project, what }: Asked) -> Result<(Value, Option<Done>)> {
        let is_done = json!({ "done": true });
        Ok(match what {
            What::Look => (serde_json::to_value(self.look(&project))?, None),
            What::Fixed { id, fix } => {
                let note = self.to_answer(&project, &id, &fix)?;
                let at = Local::now();
                self.close_at(&project, &id, at)?;
                (is_done, Some(Done::Closed { project, note, fix, at }))
            }
            What::StillWrong { id, fix, text } => {
                let (text, note) = (typed(&text)?, self.to_answer(&project, &id, &fix)?);
                self.send_back(&project, &id, &text)?;
                (is_done, Some(Done::SentBack { project, note, fix, text, at: Local::now() }))
            }
            What::TakeBack { id } => {
                note_not_taken(self, &project, &id)?;
                // A PC that was quick has taken a fixed note out of your own copy already, and it still has the note.
                if self.folder(&project, &id).is_ok() || self.who(&project).is_shared() {
                    self.check_again(&project, &id)?;
                }
                (is_done, Some(Done::TakenBack { project, id }))
            }
            What::Note { text, at } => {
                let now = Utc::now().fixed_offset();
                let at =
                    DateTime::parse_from_rfc3339(&at).ok().filter(|at| (now - at).abs() < ABOUT_NOW).unwrap_or(now);
                let id = self.noted(&project, &typed(&text)?, at, None)?;
                (json!({ "id": id }), Some(Done::Noted { project, id, text: text.trim().into(), at }))
            }
            What::Picture { id, sent } => {
                // The server knows that it's a JPEG, and puts it there under this name (cloud/src/phone-asks.ts).
                self.pictured(&project, &id, || Ok(Kind::Picture("jpg").name_of_yours()))?;
                (is_done, Some(Done::Pictured { project, id, picture: sent }))
            }
            What::Page { name } => {
                let is_news = self.open_page(&project, &name)?;
                (is_done, is_news.then_some(Done::PageOpened { project, page: name }))
            }
        })
    }

    fn look(&self, project: &str) -> Look {
        let notes = self.list().into_iter().filter(|it| it.note.status != Status::Fixed).collect();
        let mut pages = self.pages();
        if !self.knows_what_you_read(project) {
            // Otherwise every page would be new.
            for page in &mut pages {
                page.is_new = false;
                page.news.clear();
            }
        }
        Look { notes, plans: self.plans_in_order(), pages, cases: self.cases() }
    }

    /// What the note says, if it's there to check and has the fix that you saw.
    fn to_answer(&self, project: &str, id: &str, fix: &str) -> Result<Seen> {
        note_not_taken(self, project, id)?;
        let note = read(&self.folder(project, id)?)?;
        if note.status != Status::Check || note.fix != fix {
            return Err(Error::said(CHANGED));
        }
        Ok(Seen::of(id, &note))
    }

    /// Makes a note, under this name if it has one already in the cloud copy. Gives its name.
    fn noted(&self, project: &str, text: &str, at: DateTime<FixedOffset>, id: Option<&str>) -> Result<String> {
        let note = Note { text: text.into(), at: at.to_rfc3339(), problem: NO_PICTURE.into(), ..Note::default() };
        let name = id.map_or_else(|| name_of(text, &at), Into::into);
        Ok(self.create_as(project, &note, &name)?.id)
    }

    /// Gives a note of yours its picture. `put` puts the file in the note's folder and gives its name there.
    fn pictured(&self, project: &str, id: &str, put: impl FnOnce() -> Result<String>) -> Result<()> {
        let _turn = self.turn();
        let folder = self.folder(project, id)?;
        if !read(&folder)?.picture.is_empty() {
            return Err(Error::said("This note has a picture already."));
        }
        let name = put()?;
        let note = change_in(&folder, |note| {
            note.picture = name;
            note.problem.clear();
        })?;
        write_page(&folder, &note)
    }

    /// Does here what you did on a phone. What's wrong here can only be that you've done something else since. True if the
    /// picture that came is the note's now.
    pub(crate) fn catch_up_with_a_phone(&self, done: &Done, sent: &Path) -> Result<bool> {
        let went = match done {
            Done::Closed { project, note, fix, at } if self.is_as_seen(project, note, fix) => {
                self.close_at(project, &note.id, *at)
            }
            Done::SentBack { project, note, fix, text, at } => {
                if self.is_as_seen(project, note, fix) {
                    self.send_back(project, &note.id, text)
                } else {
                    // Your words are never lost.
                    self.add(project, &note.id, text, *at)
                }
            }
            Done::TakenBack { project, id } => self.check_again(project, id),
            Done::Noted { project, id, text, at } => self.noted(project, text, *at, Some(id)).map(drop),
            Done::Pictured { project, id, picture } => after::picture(&sent.join(picture).display().to_string())
                .and_then(|(from, kind)| {
                    let folder = self.folder(project, id)?;
                    let draft = Draft::copy(&from, &folder, &kind.name())?;
                    self.pictured(project, id, || draft.keep(&folder, &kind.name_of_yours()))
                }),
            Done::PageOpened { project, page } => self.open_page(project, page).map(drop),
            _ => Ok(()),
        };
        match went {
            Err(Error::Said(_)) => Ok(false),
            other => other.map(|()| matches!(done, Done::Pictured { .. })),
        }
    }

    fn is_as_seen(&self, project: &str, seen: &Seen, fix: &str) -> bool {
        let note = self.folder(project, &seen.id).and_then(|folder| read(&folder));
        note.is_ok_and(|note| note.status == Status::Check && note.fix == fix && Seen::of(&seen.id, &note) == *seen)
    }
}

impl Kind {
    /// What a picture of yours is called, and not one of a fix.
    fn name_of_yours(self) -> String {
        format!("picture.{}", self.ending())
    }
}

#[cfg(test)]
#[path = "phone_tests.rs"]
mod tests;
