//! What an AI reads about the pages of a wiki.

use std::collections::BTreeMap;
use std::fmt::Write;

use super::case_words::without_any;
use super::testing::known;
use super::wiki_inputs::{ListPages, OnePage};
use super::wiki_ties;
use crate::error::{Error, Result};
use crate::store::Store;
use crate::wiki::ListedPage;
use crate::wiki_links::page_said;

/// A page by the name an AI gives, with all of the project's.
pub(super) fn find(store: &Store, asked: &OnePage) -> Result<(ListedPage, Vec<ListedPage>)> {
    let project = known(store, &asked.project)?;
    let name = page_said(asked.page.trim().trim_matches('"'));
    let all = store.pages_of(&project);
    let page = all.iter().find(|it| it.page.name == name).cloned().ok_or_else(|| {
        Error::said(format!(
            "The wiki of {project} has no page called \"{}\". `list_pages` gives the names there are.",
            asked.page
        ))
    })?;
    Ok((page, all))
}

pub(super) fn names<'a>(all: impl IntoIterator<Item = &'a str>) -> String {
    all.into_iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ")
}

/// The links to pages that aren't there, each with the pages that have it. One in the archive isn't there either.
pub(super) fn not_written(pages: &[ListedPage]) -> BTreeMap<&str, Vec<&str>> {
    let is_there = |name: &str| pages.iter().any(|it| !it.archived && it.page.name == name);
    let mut found: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for it in pages.iter().filter(|it| !it.archived) {
        for link in it.page.links.iter().filter(|link| !is_there(link)) {
            found.entry(link).or_default().push(&it.page.name);
        }
    }
    found
}

pub(super) fn list(store: &Store, asked: &ListPages) -> Result<String> {
    let project = known(store, &asked.project)?;
    let all = store.pages_of(&project);
    let (archived, there): (Vec<_>, Vec<_>) = all.iter().partition(|it| it.archived);
    if all.is_empty() {
        return Ok(format!("The wiki of {project} has no pages yet. `send_pages` puts some in."));
    }
    let wanted = asked.kind.trim();
    let mut kinds: BTreeMap<String, Vec<&ListedPage>> = BTreeMap::new();
    for it in &there {
        if wanted.is_empty() || it.page.kind.eq_ignore_ascii_case(wanted) {
            kinds.entry(it.page.kind.clone()).or_default().push(it);
        }
    }
    if kinds.is_empty() && !wanted.is_empty() {
        let kinds: std::collections::BTreeSet<_> = there.iter().map(|it| it.page.kind.as_str()).collect();
        let kinds: Vec<_> = kinds.into_iter().collect();
        return Err(Error::said(format!("No page is of the kind \"{wanted}\". The kinds are: {}.", kinds.join(", "))));
    }
    let s = if there.len() == 1 { "" } else { "s" };
    let mut words = format!("The wiki of {project} has {} page{s}.", there.len());
    let (to_do, cases) = (wiki_ties::to_do(store, &project), store.cases_of(&project));
    let has_cases = cases.iter().any(|it| !it.archived);
    for (kind, pages) in &kinds {
        let _ = write!(words, "\n\n{kind}:");
        for it in pages {
            let _ = write!(words, "\n- `{}`: {}", it.page.name, it.page.title);
            if !it.page.version.is_empty() {
                let _ = write!(words, ", for {}", it.page.version);
            }
            if let Some(count) = to_do.get(&it.page.name) {
                let _ = write!(words, ", {count} note{} to do", if *count == 1 { "" } else { "s" });
            }
            let its = cases.iter().filter(|case| !case.archived && case.about.pages.contains(&it.page.name)).count();
            if its > 0 {
                let _ = write!(words, ", {its} test case{}", if its == 1 { "" } else { "s" });
            }
            if !it.unreadable.is_empty() {
                let _ = write!(words, ". {}", it.unreadable);
            }
        }
    }
    if has_cases {
        words += &without_any(store, &project, &cases);
    }
    let missing = not_written(&all);
    if !missing.is_empty() {
        words += "\n\nLinks to pages that aren't there yet:";
        for (name, from) in missing {
            let _ = write!(words, "\n- `{name}`, from {}", names(from));
        }
    }
    let ends: Vec<_> = there.iter().filter(|it| it.dead_end).map(|it| it.page.name.as_str()).collect();
    if !ends.is_empty() {
        let _ = write!(words, "\n\nDead ends, with nothing under \"Leads to\": {}.", names(ends));
    }
    if !archived.is_empty() {
        let _ = write!(words, "\n\nIn the archive: {}.", names(archived.iter().map(|it| it.page.name.as_str())));
    }
    Ok(words)
}

pub(super) fn page(store: &Store, asked: &OnePage) -> Result<String> {
    let (it, all) = find(store, asked)?;
    let text = store.page_text(&it.project, &it.page.name)?;
    let mut words = format!("The page `{}` in the wiki of {}.", it.page.name, it.project);
    if it.archived {
        words += " It's in the archive, so the person doesn't see it in the wiki. Sending it again puts it back.";
    }
    let from: Vec<_> = all
        .iter()
        .filter(|other| !other.archived && other.page.name != it.page.name && other.page.links.contains(&it.page.name))
        .map(|other| other.page.name.as_str())
        .collect();
    match from.is_empty() {
        true => words += "\nNo page links to it.",
        false => words += &format!("\nPages that link to it: {}.", names(from)),
    }
    let notes: Vec<_> = store.list().into_iter().filter(|note| note.project == it.project).collect();
    words += &wiki_ties::notes(&it, &notes, store);
    words += &wiki_ties::plans(&it, &notes, store);
    words += &wiki_ties::cases(&it, store);
    let _ = write!(words, "\n\nIts text, as it was sent:\n\n{}", text.trim_end());
    Ok(words)
}
