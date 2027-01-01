//! Saves the pages an AI sends or changes, each with the pictures that come with it.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use chrono::Local;

use super::Server;
use super::case_words::of_pages;
use super::pages::start;
use super::testing::known;
use super::wiki_inputs::{ChangePage, OnePage, SendPages};
use super::wiki_words::{find, names, not_written};
use crate::after;
use crate::done::Done;
use crate::error::{Error, Result as Went};
use crate::plan_check::Mistake;
use crate::wiki::{NewPicture, Sent};
use crate::wiki_check::mistakes;
use crate::wiki_form::{Page, Top, lines_of, read};
use crate::wiki_pictures::{from_here, renamed};

/// A page that can be saved.
struct Ready {
    page: Page,
    text: String,
    new: Vec<NewPicture>,
}

impl Ready {
    /// The names of the files that came with it, for Dogear to have them too.
    fn sent(&self) -> Vec<String> {
        self.new.iter().map(|picture| picture.name.clone()).collect()
    }
}

impl Server {
    pub(super) fn put_pages(&self, asked: &SendPages) -> Went<String> {
        let project = known(&self.store, &asked.project)?;
        let count = asked.pages.len();
        if count == 0 {
            return Err(Error::said("There are no pages in `pages`."));
        }
        let (mut new, mut news, mut quiet): (Vec<String>, Vec<String>, Vec<String>) = Default::default();
        let mut wrong = String::new();
        let mut left = 0;
        for (number, text) in asked.pages.iter().enumerate() {
            let page = read(text);
            let had = |all: &[String]| all.contains(&page.name);
            let went = if had(&new) || had(&news) || had(&quiet) {
                Err("\n  - Another page in this call has the same `Page:`. That one is saved, and not this one.".into())
            } else {
                self.put_one(&project, text)
            };
            match went {
                Ok(Sent { is_new: true, .. }) => new.push(page.name),
                Ok(Sent { is_news: true, .. }) => news.push(page.name),
                Ok(_) => quiet.push(page.name),
                Err(words) => {
                    left += 1;
                    let name = [&page.name, &page.title].into_iter().find(|it| !it.is_empty());
                    let name = name.map_or_else(|| format!("page {}", number + 1), |name| format!("`{name}`"));
                    let _ = write!(wrong, "\n- {name}:{words}");
                }
            }
        }
        if left == count {
            let none =
                if count == 1 { "The page isn't saved".into() } else { format!("None of the {count} pages is saved") };
            return Err(Error::said(format!("{none}. Put these right, and send it again:{wrong}")));
        }
        let mut words = String::new();
        if left > 0 {
            let _ = write!(
                words,
                "{left} of the {count} pages aren't saved. Put them right, and send only them again:{wrong}\n\n"
            );
        }
        let _ = write!(words, "In Dogear, in the wiki of {project}:");
        for (which, what) in [(&new, "New"), (&news, "Marked as changed"), (&quiet, "Replaced, without a mark")] {
            if !which.is_empty() {
                let _ = write!(words, "\n- {what}: {}", names(which.iter().map(String::as_str)));
            }
        }
        // Something else is different in the app, so what covers it may not work any more.
        Ok(words + &of_pages(&self.store, &project, &news) + &self.still_to_write(&project))
    }

    fn still_to_write(&self, project: &str) -> String {
        let all = self.store.pages_of(project);
        let missing: Vec<_> = not_written(&all).into_keys().collect();
        match missing.is_empty() {
            true => String::new(),
            false => format!(
                "\n\nLinks go to pages that aren't there yet: {}. Dogear shows them as \"not written yet\".",
                names(missing)
            ),
        }
    }

    /// Every mistake in words, each on a line of its own.
    fn put_one(&self, project: &str, text: &str) -> Result<Sent, String> {
        let say = |found: &[Mistake]| -> String {
            found.iter().map(|it| format!("\n  - Line {}: {}", it.line, it.words)).collect()
        };
        let ready = self.look_at(project, text).map_err(|found| say(&found))?;
        let at = Local::now();
        let sent = self.store.put_page(project, &ready.text, &ready.new, at);
        let sent = sent.map_err(|problem| format!("\n  - {problem}"))?;
        self.did(|| Done::Page { project: project.into(), text: ready.text.clone(), pictures: ready.sent(), at });
        Ok(sent)
    }

    /// Finds all that's wrong in a page, and where its pictures are.
    fn look_at(&self, project: &str, text: &str) -> Result<Ready, Vec<Mistake>> {
        let mut found = mistakes(text);
        let page = read(text);
        let places = page.top.get(&Top::Picture).cloned().unwrap_or_default();
        let (mut new, mut called) = (Vec::<NewPicture>::new(), Vec::new());
        for (at, picture) in places.into_iter().zip(&page.pictures).filter(|(_, picture)| !picture.file.is_empty()) {
            match self.picture_for(project, &page.name, &picture.file) {
                Ok(None) => {}
                Ok(Some(it)) => {
                    called.push((picture.file.clone(), it.name.clone()));
                    if !new.iter().any(|other| other.name == it.name) {
                        new.push(it);
                    }
                }
                Err(problem) => found.push(Mistake { line: at + 1, words: problem.to_string() }),
            }
        }
        if !found.is_empty() {
            found.sort_by_key(|mistake| mistake.line);
            return Err(found);
        }
        let name = |file: &str| {
            let new = called.iter().find(|(from, _)| from == file);
            new.map_or_else(|| file.to_string(), |(_, name)| name.clone())
        };
        // Its text has the names that the pictures have there, so that it can be sent again as it is.
        let text = if called.iter().any(|(from, to)| from != to) { renamed(text, name) } else { text.into() };
        Ok(Ready { page, text, new })
    }

    /// None if the page has it already.
    fn picture_for(&self, project: &str, page: &str, named: &str) -> Went<Option<NewPicture>> {
        if self.cloud.is_none() {
            if self.store.wiki_picture(project, page, named).is_some() {
                return Ok(None);
            }
            if Path::new(named).is_absolute() {
                return from_here(named).map(Some);
            }
            if let Some(file) = self.store.picture_of_any(project, named) {
                return Ok(Some(NewPicture { name: named.into(), file }));
            }
            return Err(Error::said(format!(
                "The wiki has no picture called \"{named}\". Give the full path of one on this computer."
            )));
        }
        // The pictures themselves are only on the person's computer, so what the page has is in its words.
        let old = self.store.page(project, page);
        if old.is_ok_and(|old| old.page.pictures.iter().any(|picture| picture.file == named)) {
            return Ok(None);
        }
        let file = PathBuf::from(self.after(named)?);
        after::picture(&file.display().to_string()).map_err(|problem| self.by_name(problem))?;
        Ok(Some(NewPicture { name: named.into(), file }))
    }

    pub(super) fn change_one(&self, asked: &ChangePage) -> Went<String> {
        if asked.change.is_empty() {
            return Err(Error::said("Say what's different in the page: its `version`, say, or one of its `sections`."));
        }
        let (it, _) = find(&self.store, &OnePage { project: asked.project.clone(), page: asked.page.clone() })?;
        let name = it.page.name;
        let old = self.store.page_text(&it.project, &name)?;
        let not_changed =
            |wrong: String| Error::said(format!("The page `{name}` isn't changed. Put these right:{wrong}"));
        let text = asked
            .change
            .made_in(&old)
            .map_err(|wrong| not_changed(wrong.into_iter().map(|words| format!("\n- {words}")).collect()))?;
        let ready = self.look_at(&it.project, &text).map_err(|found| not_changed(in_its_lines(&found, &text)))?;
        // It's how links and notes know the page.
        if ready.page.name != name {
            return Err(Error::said("A page's own name never changes."));
        }
        let at = Local::now();
        let sent = self.store.put_page(&it.project, &ready.text, &ready.new, at)?;
        self.did(|| Done::PageChanged {
            project: it.project.clone(),
            page: name.clone(),
            change: asked.change.clone(),
            pictures: ready.sent(),
            at,
        });
        let mark =
            if sent.is_news { "The person sees it marked as changed." } else { "The person sees no mark for it." };
        let back = if it.archived { " It's out of the archive again." } else { "" };
        let cases =
            if sent.is_news { of_pages(&self.store, &it.project, std::slice::from_ref(&name)) } else { String::new() };
        Ok(format!("The page `{name}` is changed. {mark}{back}{cases}{}", self.still_to_write(&it.project)))
    }

    pub(super) fn archive_one(&self, asked: &OnePage) -> Went<String> {
        let (it, all) = find(&self.store, asked)?;
        let (project, name) = (it.project, it.page.name);
        let at = Local::now();
        self.store.archive_page(&project, &name, Some(at))?;
        self.did(|| Done::PageRemoved { project: project.clone(), page: name.clone(), at });
        let has = |other: &&crate::wiki::ListedPage| {
            !other.archived && other.page.name != name && other.page.links.contains(&name)
        };
        let from: Vec<_> = all.iter().filter(has).map(|other| other.page.name.as_str()).collect();
        let links = match from.is_empty() {
            true => String::new(),
            false => format!(" These pages still link to it, and show it as not written yet: {}.", names(from)),
        };
        Ok(format!("The page `{name}` is in the archive. The person can put it back or delete it there.{links}"))
    }
}

/// With the start of each line, as the AI didn't send the whole page.
pub(super) fn in_its_lines(mistakes: &[Mistake], text: &str) -> String {
    let lines = lines_of(text);
    let one = |mistake: &Mistake| match lines.get(mistake.line - 1).map(|raw| raw.trim()).filter(|raw| !raw.is_empty())
    {
        Some(raw) => format!("\n- In \"{}\": {}", start(raw), mistake.words),
        None => format!("\n- {}", mistake.words),
    };
    mistakes.iter().map(one).collect()
}
