//! What an AI reads about a project's test cases.

use std::collections::BTreeMap;
use std::fmt::Write;

use chrono::DateTime;

use super::case_inputs::{ListCases, OneCase};
use super::pages::start;
use super::testing::known;
use super::wiki_words::names;
use crate::case_results::{State, Tested};
use crate::cases::ListedCase;
use crate::error::{Error, Result};
use crate::labels::{parts_in, same};
use crate::store::Store;
use crate::who::Who;
use crate::wiki_links::page_said;

/// How many of the times before it's worth telling at once.
const MOST_TIMES: usize = 20;

/// A test case by the name an AI gives.
pub(super) fn find(store: &Store, project: &str, named: &str) -> Result<ListedCase> {
    store.case(project, &page_said(named.trim().trim_matches('"'))).map_err(|_| {
        Error::said(format!("There's no test case called \"{named}\" in {project}. `list_cases` gives the names."))
    })
}

fn on(at: &str) -> String {
    DateTime::parse_from_rfc3339(at).map(|at| format!(" on {}", at.format("%Y-%m-%d"))).unwrap_or_default()
}

/// "Passed, last worked in 0.5.2 on 2027-01-01".
pub(super) fn stands(it: &ListedCase) -> String {
    let worked = || match &it.worked {
        Some(worked) if worked.version.is_empty() => format!("last worked{}", on(&worked.at)),
        Some(worked) => format!("last worked in {}{}", worked.version, on(&worked.at)),
        None => "never worked yet".into(),
    };
    let failed = || {
        let last = it.results.first().map(|last| last.version.as_str()).filter(|version| !version.is_empty());
        last.map_or("failed".into(), |version| format!("failed in {version}"))
    };
    match it.state {
        State::Never if it.why.is_empty() => "never tested".into(),
        State::Never => format!("never tested, and marked: \"{}\"", it.why),
        State::Passed => format!("passed, {}", worked()),
        State::Failed => format!("{}, {}", failed(), worked()),
        State::Again => format!("test again: \"{}\", {}", it.why.trim_end_matches('.'), worked()),
    }
}

/// "- `buy-a-loaf`: Buy a loaf, never tested".
pub(super) fn in_a_line(it: &ListedCase) -> String {
    format!("\n- `{}`: {}, {}", it.name, it.title, stands(it))
}

pub(super) fn list(store: &Store, asked: &ListCases) -> Result<String> {
    let project = known(store, &asked.project)?;
    let (archived, all): (Vec<_>, Vec<_>) = store.cases_of(&project).into_iter().partition(|it| it.archived);
    let pages = without_any(store, &project, &all);
    if all.is_empty() {
        let parts = store.parts(&project);
        let parts =
            if parts.is_empty() { String::new() } else { format!(" The project's parts: {}.", parts.join(", ")) };
        return Ok(format!("{project} has no test cases yet. `send_cases` puts some in.{parts}{pages}"));
    }
    let has = |said: &Option<String>, its: &str| {
        said.as_deref().map(str::trim).filter(|said| !said.is_empty()).is_none_or(|said| same(said, its))
    };
    let page = asked.page.as_deref().map(page_said).filter(|page| !page.is_empty());
    let version = asked.worked_in.as_deref().map(str::trim).filter(|version| !version.is_empty());
    let is_wanted = |it: &&ListedCase| {
        has(&asked.sort, &it.about.sort)
            && has(&asked.part, &it.about.part)
            && has(&asked.about, &it.about.who)
            && page.as_ref().is_none_or(|page| it.about.pages.contains(page))
            && asked.state.is_none_or(|state| state.is(it.state))
            && version.is_none_or(|version| it.worked.as_ref().is_some_and(|worked| worked.version == version))
    };
    let wanted: Vec<_> = all.iter().filter(is_wanted).collect();
    let mut words = match (all.len(), wanted.len()) {
        (1, 1) => format!("{project} has 1 test case."),
        (count, fit) if count == fit => format!("{project} has {count} test cases."),
        (count, fit) => format!("{fit} of the {count} test cases of {project} fit."),
    };
    let count = |state: State| wanted.iter().filter(|it| it.state == state).count();
    let all_states = [
        (State::Again, "to test again"),
        (State::Failed, "failed"),
        (State::Never, "never tested"),
        (State::Passed, "passed"),
    ];
    let counts = all_states.into_iter().map(|(state, name)| (count(state), name)).filter(|(count, _)| *count > 0);
    let counts: Vec<_> = counts.map(|(count, name)| format!("{count} {name}")).collect();
    if !counts.is_empty() {
        let _ = write!(words, " {}.", capital(&counts.join(", ")));
    }
    let mut sorts: BTreeMap<&str, Vec<&ListedCase>> = BTreeMap::new();
    for it in wanted {
        let sort = sorts.keys().find(|sort| same(sort, &it.about.sort)).copied();
        sorts.entry(sort.unwrap_or(&it.about.sort)).or_default().push(it);
    }
    for (sort, cases) in sorts {
        let _ = write!(words, "\n\n{}:", if sort.is_empty() { "Without a type" } else { sort });
        for it in cases {
            words += &in_a_line(it);
            let _ = write!(words, ". {}", labels(it));
            if !it.unreadable.is_empty() {
                let _ = write!(words, " {}", it.unreadable);
            }
        }
    }
    let types = parts_in(all.iter().map(|it| it.about.sort.clone()));
    let _ = write!(words, "\n\nTypes: {}. Parts: {}.", types.join(", "), store.parts(&project).join(", "));
    words += &pages;
    if !archived.is_empty() {
        let _ = write!(words, "\n\nIn the archive: {}.", names(archived.iter().map(|it| it.name.as_str())));
    }
    Ok(words)
}

fn capital(words: &str) -> String {
    crate::plan_step::capital(words)
}

fn labels(it: &ListedCase) -> String {
    let mut all = vec![format!("Part: {}", if it.about.part.is_empty() { "none" } else { &it.about.part })];
    if !it.about.who.is_empty() {
        all.push(format!("about {}", it.about.who));
    }
    if !it.about.pages.is_empty() {
        let s = if it.about.pages.len() == 1 { "" } else { "s" };
        all.push(format!("page{s} {}", names(it.about.pages.iter().map(String::as_str))));
    }
    all.join(", ") + "."
}

/// The pages of the wiki that no test case belongs to.
pub(super) fn without_any(store: &Store, project: &str, cases: &[ListedCase]) -> String {
    let has = |page: &String| cases.iter().any(|it| !it.archived && it.about.pages.contains(page));
    let missing: Vec<_> = store.page_names(project).into_iter().filter(|page| !has(page)).collect();
    if missing.is_empty() {
        return String::new();
    }
    format!("\n\nPages of the wiki without a test case: {}.", names(missing.iter().map(String::as_str)))
}

pub(super) fn case(store: &Store, asked: &OneCase) -> Result<String> {
    let project = known(store, &asked.project)?;
    let it = find(store, &project, &asked.case)?;
    let text = store.case_text(&project, &it.name)?;
    let mut words = format!("The test case `{}` of {project}: {}.", it.name, stands(&it));
    if it.archived {
        words += " It's in the archive, so the person doesn't see it with the others. Sending it again puts it back.";
    }
    if !it.unreadable.is_empty() {
        let _ = write!(words, " {}", it.unreadable);
    }
    if !it.yours.is_empty() {
        let _ = write!(words, "\nThe person chose these labels themselves: {}.", it.yours.join(", "));
    }
    for plan in store.begun_with(&project, &it.name) {
        let _ = write!(words, "\nThey're testing it now, in the plan `{}`.", plan.name);
    }
    let who = store.who(&project);
    let times: String = it.results.iter().take(MOST_TIMES).map(|time| one_time(time, &project, &who)).collect();
    if !times.is_empty() {
        let _ = write!(words, "\n\nEvery time it was tested, the newest first:{times}");
        if let Some(more) = it.results.len().checked_sub(MOST_TIMES).filter(|more| *more > 0) {
            let _ = write!(words, "\n- And {more} more before.");
        }
    }
    let _ = write!(words, "\n\nIts text:\n\n{}", text.trim_end());
    Ok(words)
}

fn one_time(it: &Tested, project: &str, who: &Who) -> String {
    let version = if it.version.is_empty() { String::new() } else { format!(" in {}", it.version) };
    let by = who.other(it.by).map(|name| format!(", by {name}")).unwrap_or_default();
    let how = if it.passed { "Passed" } else { "Failed" };
    let why = if it.why.is_empty() { String::new() } else { format!(", tested again: \"{}\"", it.why) };
    let mut words = format!("\n- {how}{version}{}{by}{why}", on(&it.at));
    for wrong in &it.wrong {
        let _ = write!(words, "\n  - {}: \"{}\"", wrong.step, start(&wrong.text));
    }
    if !it.notes.is_empty() {
        let notes: Vec<_> = it.notes.iter().map(|id| format!("`{project}/{id}`")).collect();
        let _ = write!(words, "\n  - Notes: {}", notes.join(", "));
    }
    words
}

/// The test cases of these pages, for the AI that changed them. Nothing if they have none.
pub(super) fn of_pages(store: &Store, project: &str, pages: &[String]) -> String {
    let all = store.cases_of(project);
    let its = all.iter().filter(|it| !it.archived && it.about.pages.iter().any(|page| pages.contains(page)));
    let words: String = its.map(in_a_line).collect();
    if words.is_empty() {
        return words;
    }
    let s = if pages.len() == 1 { "this page" } else { "these pages" };
    format!(
        "\n\nThe test cases of {s}:{words}\nFor the ones that this change in the app touches, call `test_again` and say why. \
         Change the ones whose steps aren't right any more with `send_cases`."
    )
}
