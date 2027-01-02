//! What an AI did in the cloud copy, or you with your iPhone, and doing the same here. The notes on this computer are the
//! real ones: the cloud copy only keeps a list of these, and each goes through the same checks as if the AI had been here.
//! An answer to something you've changed since isn't taken, and the AI is told to read the note again.

use std::collections::BTreeMap;
use std::path::Path;

use chrono::{DateTime, FixedOffset, Local};
use serde::{Deserialize, Serialize};

use crate::answer::Answer;
use crate::case_labels::CaseLabels;
use crate::case_results::Tested;
use crate::error::{Error, Result};
use crate::films::NewFilm;
use crate::note::{Note, Status};
use crate::plan;
use crate::plan_answers::Verdict;
use crate::plan_change::Change;
use crate::store::{Store, change_in, read, to_claude, write_page};
use crate::wiki::NewPicture;
use crate::wiki_change::PageChange;

/// A note, and what it said when the AI had it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seen {
    pub id: String,
    pub said: String,
}

/// What a note is about (labels.rs).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Labels {
    pub id: String,
    pub kind: String,
    pub part: String,
}

/// A test case, and how its steps went in the plan that they come from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentCase {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<Tested>,
}

/// What a test case is about (case_labels.rs).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelledCase {
    pub case: String,
    pub labels: CaseLabels,
}

/// The server in the cloud can be older or newer than Dogear here. Something new in this, or in what it has, waits there
/// until Dogear is updated. So nothing can be taken out, or it would wait forever.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "did", rename_all = "snake_case")]
pub enum Done {
    /// It read a note, so the note is with it.
    Read { project: String, note: Seen },
    /// It says that a note is fixed. The picture and the video are names of files it sent to the cloud copy.
    Ready { project: String, note: Seen, answer: Answer },
    /// It said what notes are about.
    Labelled { project: String, notes: Vec<Labels> },
    /// It sent a test plan.
    Plan {
        project: String,
        text: String,
        at: DateTime<Local>,
        /// As in `Changed`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        needs: Option<u32>,
    },
    /// It changed single steps of one. They're made in the plan that's here, whatever else has changed in it.
    Changed {
        project: String,
        plan: String,
        changes: Vec<Change>,
        /// What Dogear has to know to do this as it was done there, if that's more than the first one did (`KNOWS`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        needs: Option<u32>,
    },
    /// It read how a plan went: these new notes are with it, and it knows these answers.
    Told { project: String, plan: String, notes: Vec<Seen>, answers: BTreeMap<String, (Verdict, String)> },
    /// It sent a preview film, or a newer version of one. `name` is the one it got there. The video is a file it sent.
    Film { project: String, name: String, film: NewFilm, at: DateTime<Local> },
    /// It sent a page of the wiki, or a newer one with the same name. `pictures` are the files it sent for it. Its text has
    /// them by the same names.
    Page { project: String, text: String, pictures: Vec<String>, at: DateTime<Local> },
    /// It changed single things in one. They're made in the page that's here.
    PageChanged { project: String, page: String, change: PageChange, pictures: Vec<String>, at: DateTime<Local> },
    /// It took one out of the wiki, into the archive.
    PageRemoved { project: String, page: String, at: DateTime<Local> },
    /// It sent test cases, or newer ones with the same names.
    Cases { project: String, cases: Vec<SentCase>, at: DateTime<Local> },
    /// It said what test cases are about.
    CasesLabelled { project: String, cases: Vec<LabelledCase> },
    /// It said that test cases have to be tested again, or without a reason that they haven't.
    TestAgain { project: String, cases: Vec<String>, why: String, at: DateTime<Local> },
    /// It took one out of use, into the archive.
    CaseRemoved { project: String, case: String, at: DateTime<Local> },
    /// The rest is what you did yourself on your iPhone (phone.rs). You said that a note is fixed. `fix` is what the AI said
    /// about it then.
    Closed { project: String, note: Seen, fix: String, at: DateTime<Local> },
    /// You said what's still wrong.
    SentBack { project: String, note: Seen, fix: String, text: String, at: DateTime<Local> },
    /// You took back what you said about a fix.
    TakenBack { project: String, id: String },
    /// You made a note. It gets the same name here.
    Noted { project: String, id: String, text: String, at: DateTime<FixedOffset> },
    /// The picture that you chose for one: a file that the phone sent.
    Pictured { project: String, id: String, picture: String },
    /// You opened a page of the wiki.
    PageOpened { project: String, page: String },
}

/// What this Dogear knows of what's written as before and means more now. An older one would do such a thing wrongly or not
/// at all, so it waits for a newer one, as anything new does. 1: a change can have a step for one answer. 2: a plan can be
/// in a round, beside others on the same branch.
const KNOWS: u32 = 2;

impl Done {
    pub fn plan(project: String, text: String, at: DateTime<Local>) -> Self {
        let needs = (!plan::read(&text).round.is_empty()).then_some(2);
        Self::Plan { project, text, at, needs }
    }

    pub fn changed(project: &str, plan: String, changes: &[Change]) -> Self {
        let for_an_answer = |change: &Change| plan::read(&change.step).steps().any(|step| step.when.is_some());
        let needs = changes.iter().any(for_an_answer).then_some(1);
        Self::Changed { project: project.into(), plan, changes: changes.to_vec(), needs }
    }

    /// This Dogear can do it here the way it was done there.
    pub fn is_known(&self) -> bool {
        let (Self::Plan { needs, .. } | Self::Changed { needs, .. }) = self else { return true };
        needs.is_none_or(|needs| needs <= KNOWS)
    }
}

impl Seen {
    pub fn of(id: &str, note: &Note) -> Self {
        Self { id: id.into(), said: said(note) }
    }
}

/// A short stand-in for everything you said in a note, the same on every computer.
fn said(note: &Note) -> String {
    let added = note.added.iter().map(|it| &it.text);
    let again = note.still_wrong.iter().map(|it| &it.text);
    stand_in([&note.text].into_iter().chain(added).chain(again).map(|text| text.trim()))
}

/// The same for any text. It only tells whether it's another one, and nobody has a reason to fake one (FNV-1a).
pub fn stand_in<'a>(texts: impl IntoIterator<Item = &'a str>) -> String {
    // No text has the byte 255 in it, so it keeps them apart.
    stand_in_of(texts.into_iter().flat_map(|text| text.bytes().chain([255])))
}

/// The same for what's in a file.
pub(crate) fn stand_in_of(bytes: impl IntoIterator<Item = u8>) -> String {
    let mix = |hash: u64, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    format!("{:016x}", bytes.into_iter().fold(0xcbf2_9ce4_8422_2325, mix))
}

impl Done {
    /// The names of the files that were sent for it.
    pub fn files(&self) -> Vec<&str> {
        match self {
            Self::Ready { answer, .. } => vec![&answer.picture, &answer.video],
            Self::Film { film, .. } => vec![&film.video],
            Self::Pictured { picture, .. } => vec![picture],
            Self::Page { pictures, .. } | Self::PageChanged { pictures, .. } => {
                pictures.iter().map(String::as_str).collect()
            }
            _ => Vec::new(),
        }
    }
}

/// It was right there, so what's wrong here is that you've done something since.
fn was_right<T>(done: Result<T>) -> Result<()> {
    match done {
        Ok(_) | Err(Error::Said(_)) => Ok(()),
        Err(problem) => Err(problem),
    }
}

/// The pictures for a page, where they are now. One that's gone can't come any more, and the page does without it.
fn sent_in(folder: &Path, names: &[String]) -> Vec<NewPicture> {
    let there = names.iter().map(|name| NewPicture { name: name.clone(), file: folder.join(name) });
    there.filter(|it| it.file.is_file()).collect()
}

impl Store {
    /// Does here what the AI did there. `sent` is the folder with the files it sent. If you've changed or closed what
    /// it's about, or deleted it, there's nothing to do. True if the files it sent are the note's now.
    pub fn catch_up(&self, done: &Done, sent: &Path) -> Result<bool> {
        match done {
            Done::Read { project, note } => self.was_read(project, note)?,
            Done::Ready { project, note, answer } => return self.was_answered(project, note, answer, sent),
            Done::Labelled { project, notes } => {
                for Labels { id, kind, part } in notes.iter().filter(|it| self.folder(project, &it.id).is_ok()) {
                    self.label_for_you(project, id, kind, part)?;
                }
            }
            Done::Plan { project, text, at, .. } => self.add_plan(project, text, *at).map(drop)?,
            Done::Changed { project, plan, changes, .. } => match self.change_plan(project, plan, changes, false) {
                // They were right there, so what's wrong is that the plan here isn't the same any more.
                Ok(_) | Err(Error::Said(_)) => {}
                Err(problem) => return Err(problem),
            },
            Done::Told { project, plan, notes, answers } => {
                notes.iter().try_for_each(|note| self.was_read(project, note))?;
                let Ok(plan) = self.plan(project, plan) else { return Ok(false) };
                self.change_answers(&plan, |kept| {
                    for (key, answer) in &plan.answers {
                        if answers
                            .get(key)
                            .is_some_and(|(verdict, text)| (*verdict, text) == (answer.verdict, &answer.text))
                        {
                            // One you gave by answering a note is written down now, too.
                            kept.steps.entry(key.clone()).or_insert_with(|| answer.clone()).told = true;
                        }
                    }
                })?;
            }
            Done::Film { project, name, film, at } => {
                let film = NewFilm { video: sent.join(&film.video).display().to_string(), ..film.clone() };
                match self.add_film_as(project, name, film, *at) {
                    // It was right there. What can be wrong here is that the file is gone.
                    Ok(_) | Err(Error::Said(_)) => {}
                    Err(problem) => return Err(problem),
                }
            }
            Done::Page { project, text, pictures, at } => {
                was_right(self.put_page(project, text, &sent_in(sent, pictures), *at))?;
            }
            Done::PageChanged { project, page, change, pictures, at } => {
                let Ok(text) = self.page_text(project, page) else { return Ok(false) };
                if let Ok(text) = change.made_in(&text) {
                    was_right(self.put_page(project, &text, &sent_in(sent, pictures), *at))?;
                }
            }
            Done::PageRemoved { project, page, at } => was_right(self.archive_page(project, page, Some(*at)))?,
            Done::Cases { project, cases, at } => {
                cases.iter().try_for_each(|it| was_right(self.put_case(project, &it.text, it.first.clone(), *at)))?;
            }
            Done::CasesLabelled { project, cases } => {
                cases.iter().try_for_each(|it| was_right(self.label_case_for_you(project, &it.case, &it.labels)))?;
            }
            Done::TestAgain { project, cases, why, at } => {
                cases.iter().try_for_each(|case| was_right(self.test_case_again(project, case, why, *at)))?;
            }
            Done::CaseRemoved { project, case, at } => was_right(self.archive_case(project, case, Some(*at)))?,
            Done::Closed { .. }
            | Done::SentBack { .. }
            | Done::TakenBack { .. }
            | Done::Noted { .. }
            | Done::Pictured { .. }
            | Done::PageOpened { .. } => return self.catch_up_with_a_phone(done, sent),
        }
        Ok(false)
    }

    fn was_read(&self, project: &str, seen: &Seen) -> Result<()> {
        let _turn = self.turn();
        let Ok(folder) = self.folder(project, &seen.id) else { return Ok(()) };
        let note = read(&folder)?;
        if note.status != Status::New && !(note.status == Status::Claude && note.unread) {
            return Ok(());
        }
        let note = change_in(&folder, |note| {
            let same = said(note) == seen.said;
            to_claude(note);
            note.unread = !same;
        })?;
        write_page(&folder, &note)
    }

    fn was_answered(&self, project: &str, seen: &Seen, answer: &Answer, sent: &Path) -> Result<bool> {
        let Ok(folder) = self.folder(project, &seen.id) else { return Ok(false) };
        if said(&read(&folder)?) != seen.said {
            self.change(project, &seen.id, |note| note.unread = note.status == Status::Claude)?;
            return Ok(false);
        }
        let here = |name: &str| if name.is_empty() { String::new() } else { sent.join(name).display().to_string() };
        let answer = Answer { picture: here(&answer.picture), video: here(&answer.video), ..answer.clone() };
        match self.ready_to_check(project, &seen.id, answer) {
            Ok(_) => Ok(true),
            // It was right there, so what's wrong is that you've done something since.
            Err(Error::Said(_)) => Ok(false),
            Err(problem) => Err(problem),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::note::Added;

    fn noted(text: &str) -> (tempfile::TempDir, Store, String) {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().join("notes"));
        let id = store.create("Town", &Note { text: text.into(), ..Note::default() }, Local::now()).unwrap().id;
        (folder, store, id)
    }

    fn seen(store: &Store, id: &str) -> Seen {
        Seen::of(id, &store.one("Town", id).unwrap().note)
    }

    fn now(store: &Store, id: &str) -> (Status, bool) {
        let note = store.one("Town", id).unwrap().note;
        (note.status, note.unread)
    }

    fn fixed(note: Seen) -> Done {
        let answer = Answer { fix: "Moved it".into(), picture: "a.png".into(), ..Answer::default() };
        Done::Ready { project: "Town".into(), note, answer }
    }

    #[test]
    fn a_note_that_was_read_and_answered_there_is_here_too() {
        let (folder, store, id) = noted("The door is stuck");
        let note = seen(&store, &id);
        let read = Done::Read { project: "Town".into(), note: note.clone() };
        // As it's kept in between.
        let read: Done = serde_json::from_str(&serde_json::to_string(&read).unwrap()).unwrap();
        store.catch_up(&read, folder.path()).unwrap();
        assert_eq!(now(&store, &id), (Status::Claude, false));
        fs::write(folder.path().join("a.png"), b"\x89PNG\r\n\x1a\n...").unwrap();
        store.catch_up(&fixed(note.clone()), folder.path()).unwrap();
        let listed = store.one("Town", &id).unwrap();
        assert_eq!((listed.note.status, listed.note.fix_picture.as_str()), (Status::Check, "fix.png"));
        assert!(listed.folder.join("fix.png").is_file());
        // Yours to decide, and it stays that way.
        store.close("Town", &id).unwrap();
        store.catch_up(&fixed(note), folder.path()).unwrap();
        assert_eq!(now(&store, &id), (Status::Fixed, false));
    }

    #[test]
    fn an_answer_to_something_you_changed_since_isnt_taken() {
        let (folder, store, id) = noted("The door is stuck");
        let note = seen(&store, &id);
        store.add("Town", &id, "And it's the wrong colour", Local::now()).unwrap();
        store.catch_up(&Done::Read { project: "Town".into(), note: note.clone() }, folder.path()).unwrap();
        assert_eq!(now(&store, &id), (Status::Claude, true));
        store.catch_up(&fixed(note), folder.path()).unwrap();
        assert_eq!(now(&store, &id), (Status::Claude, true));
        // It has read that now.
        store.catch_up(&Done::Read { project: "Town".into(), note: seen(&store, &id) }, folder.path()).unwrap();
        assert_eq!(now(&store, &id), (Status::Claude, false));
    }

    #[test]
    fn labels_come_over_but_yours_stay() {
        let (folder, store, id) = noted("Too dark");
        let labels = |kind: &str| {
            let notes = [&id, "gone"].map(|id| Labels { id: id.into(), kind: kind.into(), part: "Lamps".into() });
            Done::Labelled { project: "Town".into(), notes: notes.to_vec() }
        };
        let kind = || store.one("Town", &id).unwrap().note.kind;
        store.catch_up(&labels("look"), folder.path()).unwrap();
        assert_eq!((kind().as_str(), now(&store, &id)), ("look", (Status::New, false)));
        store.label("Town", &id, "idea", "").unwrap();
        store.catch_up(&labels("look"), folder.path()).unwrap();
        assert_eq!(kind(), "idea");
    }

    #[test]
    fn a_note_you_deleted_stops_nothing() {
        let (folder, store, id) = noted("Gone soon");
        let note = seen(&store, &id);
        fs::remove_dir_all(store.folder("Town", &id).unwrap()).unwrap();
        store.catch_up(&Done::Read { project: "Town".into(), note: note.clone() }, folder.path()).unwrap();
        store.catch_up(&fixed(note), folder.path()).unwrap();
    }

    #[test]
    fn a_plan_and_what_was_read_of_its_answers_come_over() {
        let (folder, store, id) = noted("Seen on the way");
        let (project, at) = (String::from("Town"), Local::now());
        let text = "# Rain\nBranch: rain\n\n- One\n- Two\n".to_string();
        store.catch_up(&Done::plan(project.clone(), text, at), folder.path()).unwrap();
        let plan = store.plans().remove(0);
        let keys: Vec<_> = plan.plan.steps().map(|step| step.key.clone()).collect();
        store.answer_step("Town", &plan.name, &keys[0], Some((Verdict::Done, "")), true).unwrap();
        store.answer_step("Town", &plan.name, &keys[1], Some((Verdict::Wrong, "It's dry")), true).unwrap();
        let answers = BTreeMap::from([
            (keys[0].clone(), (Verdict::Done, String::new())),
            (keys[1].clone(), (Verdict::Wrong, "Something else".into())),
        ]);
        let told = Done::Told { project, plan: plan.name.clone(), notes: vec![seen(&store, &id)], answers };
        store.catch_up(&told, folder.path()).unwrap();
        let plan = store.plan("Town", &plan.name).unwrap();
        assert!(plan.answers[&keys[0]].told && !plan.answers[&keys[1]].told, "you said something else since");
        assert_eq!(now(&store, &id), (Status::Claude, false));
    }

    #[test]
    fn what_you_said_has_the_same_stand_in_everywhere() {
        let mut note = Note { text: "The door is stuck".into(), ..Note::default() };
        let first = said(&note);
        assert_eq!(first, "b1d5022f20fd9315");
        note.added.push(Added::default());
        assert_ne!(first, said(&note));
        note.added.clear();
        note.status = Status::Check;
        assert_eq!(first, said(&note));
    }
}
