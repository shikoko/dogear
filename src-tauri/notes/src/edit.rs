//! Changing what you said in a note after you made it, and adding to it.

use chrono::{DateTime, Local};

use crate::error::{Error, Result};
use crate::note::{Added, Also, Note, Status};
use crate::plan_answers::Answer;
use crate::store::{Store, read, write, write_page};

impl Store {
    /// Changes what you said.
    pub fn edit(&self, project: &str, id: &str, text: &str) -> Result<()> {
        let text = typed(text)?;
        let mut before = String::new();
        let note = self.rewrite(project, id, |note| {
            before = std::mem::replace(&mut note.text, text);
            Ok(())
        })?;
        self.reword_step(project, id, &note, &before)
    }

    /// Adds something to it.
    pub fn add(&self, project: &str, id: &str, text: &str, now: DateTime<Local>) -> Result<()> {
        let (text, by) = (typed(text)?, self.who(project).me);
        self.rewrite(project, id, |note| {
            note.added.push(Added { text, at: now.to_rfc3339(), tries: note.still_wrong.len(), by });
            Ok(())
        })?;
        Ok(())
    }

    /// You saw what somebody else noted, or you take that back. Claude hears of it with the note, and has nothing to do again.
    pub fn same_here(&self, project: &str, id: &str, saw: bool, now: DateTime<Local>) -> Result<()> {
        let by = self.who(project).me;
        if by == 0 {
            return Err(Error::said("This project isn't shared."));
        }
        self.change_page(project, id, |note| {
            note.also.retain(|it| it.by != by);
            if saw {
                note.also.push(Also { by, at: now.to_rfc3339() });
            }
        })
    }

    /// Puts the note on another page of the project's wiki, or on none. Claude has nothing to do again for it.
    pub fn put_on_page(&self, project: &str, id: &str, page: &str) -> Result<()> {
        if !page.is_empty() {
            self.page_file(project, page)?;
        }
        self.change_page(project, id, |note| note.page = page.into())
    }

    /// Changes what you added, by its number, or removes it if there's no text.
    pub fn edit_added(&self, project: &str, id: &str, at: usize, text: &str) -> Result<()> {
        self.rewrite(project, id, |note| {
            let added = note.added.get_mut(at).ok_or_else(|| Error::said("That isn't in the note any more."))?;
            added.text = text.trim().to_string();
            note.added.retain(|it| !it.text.is_empty());
            Ok(())
        })?;
        Ok(())
    }

    /// Claude has to hear about it, if the note is there already.
    fn rewrite(&self, project: &str, id: &str, change: impl FnOnce(&mut Note) -> Result<()>) -> Result<Note> {
        let _turn = self.turn();
        let folder = self.folder(project, id)?;
        let mut note = read(&folder)?;
        change(&mut note)?;
        note.unread |= note.status == Status::Claude;
        write(&folder, &note)?;
        write_page(&folder, &note)?;
        Ok(note)
    }

    /// If you made the note at a step of a test plan, the step's answer is what the note said.
    fn reword_step(&self, project: &str, id: &str, note: &Note, before: &str) -> Result<()> {
        if note.plan.is_empty() {
            return Ok(());
        }
        // You may have deleted the plan.
        let Ok(plan) = self.plan(project, &note.plan) else { return Ok(()) };
        let its = |answer: &Answer| answer.its_notes().cloned().collect::<Vec<_>>();
        let said = |answer: &Answer| self.in_your_words(project, &its(answer), Some((id, before)));
        let is_its = |answer: &Answer| its(answer).iter().any(|its| its == id) && answer.text == said(answer);
        // The agent may have written the step in another way since.
        let Some(key) = plan.step(&note.step).map(|step| step.key.as_str()) else { return Ok(()) };
        if !plan.answers.get(key).is_some_and(is_its) {
            return Ok(());
        }
        self.change_answers(&plan, |answers| {
            if let Some(answer) = answers.steps.get_mut(key).filter(|answer| is_its(answer)) {
                answer.text = self.in_your_words(project, &its(answer), None);
                answer.told = false;
            }
        })
    }
}

fn typed(text: &str) -> Result<String> {
    match text.trim() {
        "" => Err(Error::said("Type something first.")),
        text => Ok(text.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::plan_answers::Verdict;
    use crate::store::Listed;

    fn made(text: &str) -> (tempfile::TempDir, Store, Listed) {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        let made = store.create("Town", &Note { text: text.into(), ..Note::default() }, Local::now()).unwrap();
        (folder, store, made)
    }

    #[test]
    fn a_note_can_be_changed_and_added_to() {
        let (_folder, store, made) = made("The bench blocks teh door");
        store.edit("Town", &made.id, " The bench blocks the door\n").unwrap();
        store.add("Town", &made.id, "Only after loading", Local::now()).unwrap();
        store.add("Town", &made.id, "And the window", Local::now()).unwrap();
        let note = store.one("Town", &made.id).unwrap().note;
        assert_eq!((note.text.as_str(), note.status, note.unread), ("The bench blocks the door", Status::New, false));
        assert_eq!(
            note.added.iter().map(|it| it.text.as_str()).collect::<Vec<_>>(),
            ["Only after loading", "And the window"]
        );
        let page = fs::read_to_string(made.folder.join("note.md")).unwrap();
        assert!(page.contains("> The bench blocks the door") && page.contains("> Only after loading"), "{page}");

        store.edit_added("Town", &made.id, 1, "And both windows").unwrap();
        store.edit_added("Town", &made.id, 0, " ").unwrap();
        let note = store.one("Town", &made.id).unwrap().note;
        assert_eq!(note.added.iter().map(|it| it.text.as_str()).collect::<Vec<_>>(), ["And both windows"]);
        assert!(!fs::read_to_string(made.folder.join("note.md")).unwrap().contains("Only after loading"));
    }

    #[test]
    fn nothing_typed_changes_nothing() {
        let (_folder, store, made) = made("Too dark");
        assert!(store.edit("Town", &made.id, " \n").is_err() && store.add("Town", &made.id, "", Local::now()).is_err());
        assert!(store.edit_added("Town", &made.id, 0, "Here").is_err());
        assert_eq!(store.one("Town", &made.id).unwrap().note, made.note);
    }

    #[test]
    fn claude_hasnt_read_a_change_until_it_gets_the_note_again() {
        let (_folder, store, made) = made("Too dark");
        let unread = || store.one("Town", &made.id).unwrap().note.unread;
        store.give("Town", &made.id).unwrap();
        assert!(!unread());
        store.add("Town", &made.id, "By the well", Local::now()).unwrap();
        assert!(unread());
        store.give("Town", &made.id).unwrap();
        assert!(!unread());
        // What's added after a fix that didn't do it comes after that.
        store.send_back("Town", &made.id, "Still dark").unwrap();
        store.add("Town", &made.id, "At night", Local::now()).unwrap();
        let tries: Vec<_> = store.one("Town", &made.id).unwrap().note.added.iter().map(|it| it.tries).collect();
        assert_eq!((tries.as_slice(), unread()), ([0, 1].as_slice(), true));
    }

    #[test]
    fn the_step_it_was_made_at_says_the_same() {
        let (folder, store, _) = made("Too dark");
        fs::create_dir_all(folder.path().join("Town/plans")).unwrap();
        fs::write(folder.path().join("Town/plans/rain.md"), "# Rain\n\n- Look at the rain\n- Go inside\n").unwrap();
        let wrong = Note { text: "It rains insid".into(), ..Note::default() };
        store.wrong_at("Town", "rain", "look at the rain", &wrong, Local::now()).unwrap();
        let id = store.list().into_iter().find(|it| it.note.plan == "rain").unwrap().id;
        let said = || store.plan("Town", "rain").unwrap().answers["look at the rain"].text.clone();
        store.edit("Town", &id, "It rains inside").unwrap();
        assert_eq!(said(), "It rains inside");
        // Not if you said something else there since.
        store.answer_step("Town", "rain", "look at the rain", Some((Verdict::Wrong, "It snows")), true).unwrap();
        store.edit("Town", &id, "It rains in the bakery").unwrap();
        assert_eq!(said(), "It snows");
        // The agent gave the step an id.
        store.edit("Town", &id, "It snows").unwrap();
        fs::write(folder.path().join("Town/plans/rain.md"), "# Rain\n\n- Look at the rain [id: rain]\n").unwrap();
        store.edit("Town", &id, "It snows inside").unwrap();
        assert_eq!(store.plan("Town", "rain").unwrap().answers["rain"].text, "It snows inside");
    }

    #[test]
    fn a_note_goes_to_another_page_or_to_none() {
        let (_folder, store, made) = made("The rope is too short");
        store.put_page("Town", "# Well\nPage: well\nKind: Places", &[], Local::now()).unwrap();
        store.put_on_page("Town", &made.id, "well").unwrap();
        assert_eq!(store.one("Town", &made.id).unwrap().note.page, "well");
        assert!(fs::read_to_string(made.folder.join("note.md")).unwrap().contains("`../pages/well.md`"));
        assert!(store.put_on_page("Town", &made.id, "mill").is_err(), "there's no such page");
        store.put_on_page("Town", &made.id, "").unwrap();
        assert_eq!(store.one("Town", &made.id).unwrap().note.page, "");
    }
}
