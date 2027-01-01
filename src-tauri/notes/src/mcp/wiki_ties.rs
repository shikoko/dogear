//! What an AI reads about the notes and the test plans of a wiki's page.

use std::collections::BTreeMap;
use std::fmt::Write;

use super::case_words::in_a_line;
use super::pages::{note_in_a_line, start};
use crate::note::Status;
use crate::plan_answers::Verdict;
use crate::plan_result_notes::notes_of;
use crate::plan_results::title_of;
use crate::plans::ListedPlan;
use crate::store::{Listed, Store};
use crate::wiki::ListedPage;

/// How many notes of each page are still to do.
pub(super) fn to_do(store: &Store, project: &str) -> BTreeMap<String, usize> {
    let mut found = BTreeMap::new();
    for it in store.list().into_iter().filter(|it| it.project == project && is_open(it) && it.note.is_to_do()) {
        *found.entry(it.note.page).or_default() += 1;
    }
    found
}

fn is_open(listed: &Listed) -> bool {
    listed.unreadable.is_empty()
}

/// Its notes, the newest first, but for how many of them are fixed only their number. Nothing if it has none.
pub(super) fn notes(page: &ListedPage, all: &[Listed], store: &Store) -> String {
    let its = all.iter().filter(|it| it.project == page.project && it.note.page == page.page.name && is_open(it));
    let (fixed, open): (Vec<_>, Vec<_>) = its.partition(|it| it.note.status == Status::Fixed);
    let who = store.who(&page.project);
    let mut words = String::new();
    for it in &open {
        let _ = write!(words, "\n- {}", note_in_a_line(it, &who));
    }
    if !fixed.is_empty() {
        let _ = write!(words, "\n- And {} fixed.", fixed.len());
    }
    if words.is_empty() { words } else { format!("\n\nIts notes:{words}") }
}

/// The test plans about it, the newest first, each with its version and what was wrong. Nothing if there are none.
pub(super) fn plans(page: &ListedPage, notes: &[Listed], store: &Store) -> String {
    let all = store.plans();
    let its = all.iter().filter(|plan| plan.project == page.project && plan.unreadable.is_empty());
    let words: String = its.filter_map(|plan| in_words(plan, &page.page.name, notes)).collect();
    if words.is_empty() { words } else { format!("\n\nThe test plans about it:{words}") }
}

/// Its test cases, each with how it stands. Nothing if there are none.
pub(super) fn cases(page: &ListedPage, store: &Store) -> String {
    let its = store.cases_of(&page.project).into_iter();
    let its = its.filter(|it| !it.archived && it.about.pages.contains(&page.page.name));
    let words: String = its.map(|it| in_a_line(&it)).collect();
    if words.is_empty() { words } else { format!("\n\nIts test cases:{words}") }
}

/// None if none of its steps are about the page.
fn in_words(plan: &ListedPlan, page: &str, notes: &[Listed]) -> Option<String> {
    let steps = plan.steps_about(page);
    if steps.is_empty() {
        return None;
    }
    let made: Vec<&Listed> =
        notes.iter().filter(|it| it.project == plan.project && it.note.plan == plan.name).collect();
    let answers: Vec<_> = steps.iter().filter_map(|step| Some((*step, plan.answers.get(&step.key)?))).collect();
    let wrong: Vec<_> = answers.iter().filter(|(_, answer)| answer.verdict == Verdict::Wrong).collect();
    let version = if plan.plan.version.is_empty() { String::new() } else { format!(" for {}", plan.plan.version) };
    let how = match (answers.len(), wrong.len()) {
        (0, _) => "not tested yet".to_string(),
        (some, 0) if some == steps.len() => "all fine".into(),
        (some, bad) => {
            let left = if some == steps.len() { String::new() } else { format!(", {} not tested", steps.len() - some) };
            format!("{bad} of {} wrong{left}", steps.len())
        }
    };
    let mut words = format!("\n- `{}` (\"{}\"){version}: {how}", plan.name, title_of(plan));
    for (step, answer) in wrong {
        let _ = write!(words, "\n  - {}: \"{}\"", step.in_words(", "), start(&answer.text));
        for note in notes_of(step, answer, notes, &made) {
            let _ = write!(words, " (`{}/{}`)", note.project, note.id);
        }
    }
    Some(words)
}
