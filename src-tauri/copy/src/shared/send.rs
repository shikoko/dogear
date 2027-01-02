//! Sends what's different here: each note, plan, film and page as a whole, so that nobody reads about a picture that isn't there.

use std::collections::BTreeMap;

use dogear_notes::shared::is_only_the_place;
use dogear_notes::shared::place::Place;

use super::asks::{Answered, Edit};
use super::follow::{OfProject, One};
use super::here::{Bundle, Whose, bundles, is_deleted, made_from};
use super::outbox::Ready;
use super::seen::One as Known;
use crate::Result;
use crate::what::{Item, What};

/// How far it came.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Went {
    All,
    /// Somebody else changed something since, so that has to be done here first.
    Behind,
    /// It was told to stop.
    Stopped,
}

/// What you said at a plan's steps, and how a test run went, also goes when there's no room for the pictures and the films.
/// None if it isn't about that.
fn answers_without_files(items: &[Item]) -> Option<Vec<Item>> {
    let words: Vec<_> = items.iter().filter(|item| matches!(item.what, What::Words(_))).cloned().collect();
    let is_answers = |item: &Item| matches!(Place::of(&item.path), Some(Place::Answers(_) | Place::TestRun(_)));
    (words.len() < items.len() && words.iter().any(is_answers)).then_some(words)
}

impl One<'_> {
    pub fn send(&mut self, of: &mut OfProject, me: u32, left: &mut dyn FnMut(usize) -> bool) -> Result<Went> {
        let (mut all, mut unreadable) = bundles(self.store, &self.project.here, self.seen)?;
        if self.fetch_the_rest(&all)? {
            (all, unreadable) = bundles(self.store, &self.project.here, self.seen)?;
        }
        let mut gone = self.gone(&all, &unreadable);
        // Someone may have taken out the disk that the notes are on.
        if !self.store.root().join(&self.project.here).is_dir() {
            return Ok(Went::All);
        }
        // What's only deleted goes first, as it makes room.
        let known: Vec<_> = all.iter().map(|bundle| bundle.whose.clone()).collect();
        let only_gone: Vec<_> = gone.keys().filter(|whose| !known.contains(whose)).cloned().collect();
        let only_gone = only_gone.into_iter().map(|whose| Bundle { whose, items: Vec::new(), missing: Vec::new() });
        let mut changes = Vec::new();
        for Bundle { whose, mut items, .. } in only_gone.chain(all) {
            items.retain(|item| self.is_new(item));
            if let Whose::Answers(plan) = &whose {
                let lock = of.locks.iter().find(|lock| lock.plan == *plan);
                if lock.is_none_or(|lock| lock.person != me) {
                    items.retain(|item| !self.is_only_looked_at(item));
                }
                if lock.is_some_and(|lock| lock.person != me) && !items.is_empty() {
                    of.locked.push(plan.clone());
                    continue;
                }
            }
            let gone = gone.remove(&whose).unwrap_or_default();
            if !items.is_empty() || !gone.is_empty() {
                changes.push((whose, items, gone));
            }
        }
        let mut notes = changes.iter().filter(|(whose, ..)| matches!(whose, Whose::Note(_))).count();
        for (whose, items, gone) in changes {
            if !left(notes) {
                return Ok(Went::Stopped);
            }
            notes -= usize::from(matches!(whose, Whose::Note(_)));
            if self.change(of, items, gone)? == Went::Behind {
                return Ok(Went::Behind);
            }
        }
        Ok(Went::All)
    }

    /// Someone looks at a plan that they aren't on, which nobody else has to know.
    fn is_only_looked_at(&self, item: &Item) -> bool {
        let What::Words(words) = &item.what else { return false };
        matches!(Place::of(&item.path), Some(Place::Answers(_)))
            && is_only_the_place(&self.seen.words(&item.path).unwrap_or_default(), words)
    }

    fn is_new(&self, item: &Item) -> bool {
        match (self.seen.files.get(&item.path).filter(|one| !one.gone), made_from(&item.path)) {
            (None, _) => !self.outbox.is_hopeless(item),
            // It's sent with the picture that it's made from, whoever has that one.
            (Some(_), Some(picture)) => {
                self.seen.files.get(picture).is_none_or(|one| !one.has_to_come() && one.stamp != item.stamp)
            }
            // What's there is newer, and couldn't be taken yet.
            (Some(one), None) => !one.has_to_come() && one.stamp != item.stamp,
        }
    }

    /// What's there and was deleted here, with what it was a part of.
    fn gone(&self, all: &[Bundle], unreadable: &[Whose]) -> BTreeMap<Whose, Vec<String>> {
        let mut gone: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (path, _) in self.seen.files.iter().filter(|(_, one)| !one.gone) {
            let Some(place) = Place::of(path) else { continue };
            let whose = Whose::of(place);
            // Words that couldn't be taken were never here, and they can name other files than the ones that are.
            let was_here = self.seen.files.get(&place.words().path()).is_some_and(|one| one.gone || !one.has_to_come());
            if unreadable.contains(&whose) || !was_here {
                continue;
            }
            let bundle = all.iter().find(|bundle| bundle.whose == whose);
            let is_here = |path: &str| {
                bundle.is_some_and(|it| {
                    it.items.iter().any(|item| item.path == path) || it.missing.iter().any(|it| it == path)
                })
            };
            let is_deleted = |place| is_deleted(&self.store.place(&self.project.here, place));
            let is_gone = match place {
                // Its words don't name it any more, or they're gone too.
                file if file.is_file() => {
                    let known = bundle.is_some() || is_deleted(place.words());
                    known && !is_here(path) && !made_from(path).is_some_and(is_here)
                }
                // How its commands went can also only be known there.
                Place::Runs(name) => is_deleted(Place::Plan(name)),
                _ => is_deleted(place),
            };
            if !is_gone {
                continue;
            }
            // A plan goes with its answers and its test run, or not at all.
            let whose = match whose {
                Whose::Answers(name) | Whose::Run(name) if is_deleted(Place::Plan(&name)) => Whose::Plan(name),
                whose => whose,
            };
            gone.entry(whose).or_default().push(path.clone());
        }
        gone
    }

    fn change(&mut self, of: &mut OfProject, items: Vec<Item>, gone: Vec<String>) -> Result<Went> {
        let is_note = items.iter().any(|item| item.path.ends_with("/note.json"));
        let without_files = answers_without_files(&items);
        let sent = if items.iter().map(|item| item.size).sum::<u64>() > self.free {
            Ok(None)
        } else {
            self.outbox.send(self.server, &self.project.there, items)
        };
        let ready = match (self.unless_said(sent, of)?, without_files) {
            (None, _) => return Ok(Went::All),
            (Some(None), Some(words)) => return self.change(of, words, gone),
            (Some(None), None) => {
                of.waiting += usize::from(is_note);
                return Ok(Went::All);
            }
            (Some(Some(ready)), _) => ready,
        };
        let edit =
            |path: &str, edit: Edit| Edit { path: self.path_there(path), was: self.seen.number_of(path), ..edit };
        let set: Vec<_> = ready.iter().map(|one| edit(&one.edit.path, one.edit.clone())).collect();
        let out: Vec<_> = gone.iter().map(|path| edit(path, Edit::default())).collect();
        if set.is_empty() && out.is_empty() {
            return Ok(Went::All);
        }
        let answer = self.server.change_shared(&self.project.there, &set, &out);
        let answer = self.unless_said(answer, of)?;
        if !matches!(answer, Some(Answered::Behind(_))) {
            self.outbox.forget(ready.iter().map(|one| one.edit.path.as_str()));
        }
        match answer {
            Some(Answered::Numbers(numbers)) => self.changed(ready, &gone, &numbers).map(|()| Went::All),
            Some(Answered::Behind(_)) => Ok(Went::Behind),
            Some(Answered::Locked(lock)) => {
                of.locked.push(lock.plan);
                Ok(Went::All)
            }
            None => Ok(Went::All),
        }
    }

    /// It's the same there as here now.
    fn changed(&mut self, ready: Vec<Ready>, gone: &[String], numbers: &BTreeMap<String, u64>) -> Result<()> {
        let number = |path: &str| numbers.get(&self.path_there(path)).copied().unwrap_or_default();
        let gone: Vec<_> = gone.iter().map(|path| (path, number(path))).collect();
        let ready: Vec<_> = ready.into_iter().map(|one| (number(&one.edit.path), one)).collect();
        for (number, Ready { edit: Edit { path, text, .. }, stamp, size }) in ready {
            self.free = self.free.saturating_sub(size);
            match text {
                Some(text) => self.seen.keep_words(&path, number, &text)?,
                None => drop(self.seen.files.insert(path, Known { number, gone: false, stamp, size })),
            }
        }
        for (path, number) in gone {
            self.seen.is_gone(path, number);
        }
        // If nobody else changed anything in between, there's no need to hear of these again.
        let (first, last) = (numbers.values().min().copied(), numbers.values().max().copied());
        if let (Some(first), Some(last)) = (first, last)
            && first == self.seen.number + 1
            && last - first + 1 == numbers.len() as u64
        {
            self.seen.number = last;
        }
        Ok(())
    }
}
