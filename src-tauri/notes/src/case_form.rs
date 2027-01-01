//! A test case, as it's read from the Markdown that an AI wrote: what it's about, and steps like a test plan's. It's read
//! kindly, as a plan is. The mistakes in one are in case_check.rs, and what's known about it is in cases.rs.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::plan::{self, Line, Step, line, plain};
use crate::plan_keys::normal;
use crate::plan_parts::{What, part};
use crate::plan_step::own_id;
use crate::wiki_form::{alone, fenced, lines_of};
use crate::wiki_links::{page_name, page_said};

/// The lines about the test case itself, under its title.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum Top {
    Case,
    Type,
    Part,
    About,
    Page,
}

impl Top {
    /// In the order they're written in.
    pub(crate) const ALL: [Self; 5] = [Self::Case, Self::Type, Self::Part, Self::About, Self::Page];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Case => "Case:",
            Self::Type => "Type:",
            Self::Part => "Part:",
            Self::About => "About:",
            Self::Page => "Page:",
        }
    }

    /// "Type: Quest" is the type, and gives what's after the colon.
    pub(crate) fn said(raw: &str) -> Option<(Self, &str)> {
        let words = raw.trim().trim_start_matches('*');
        Self::ALL.into_iter().find_map(|top| {
            let name = words.get(..top.name().len()).filter(|start| start.eq_ignore_ascii_case(top.name()))?;
            Some((top, words[name.len()..].trim_start_matches('*').trim()))
        })
    }
}

/// What a test case is found and sorted by.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct About {
    /// In the project's own words: "Quest", "Interaction".
    #[serde(rename = "type")]
    pub sort: String,
    /// The part of the app, as the notes have it (labels.rs).
    pub part: String,
    /// The person or place it's about. Empty for most.
    #[serde(rename = "about")]
    pub who: String,
    /// The names of the pages of the wiki that it belongs to.
    pub pages: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Case {
    /// What `Case:` says. It never changes, and plans know it by that.
    pub name: String,
    pub title: String,
    pub about: About,
    /// What's over its steps, as it was written.
    pub text: String,
    pub steps: Vec<Step>,
    /// Where the lines about it are, from 0.
    pub(crate) top: BTreeMap<Top, Vec<usize>>,
    /// Where they end, or would go.
    pub(crate) head: usize,
    /// The lines after them.
    pub(crate) body: Range<usize>,
}

/// The names in "bakery, ana".
pub(crate) fn pages_said(said: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for name in said.split(',').map(page_said).filter(|name| !name.is_empty()) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

pub fn read(text: &str) -> Case {
    let lines = lines_of(text);
    let mut case = Case::default();
    let first = lines.iter().position(|raw| !raw.trim().is_empty());
    let title = first.and_then(|at| match line(lines[at]) {
        Line::Heading(1, words) => Some((at, plain(words))),
        _ => None,
    });
    let from = title.map_or(0, |(at, title)| {
        case.title = title;
        at + 1
    });
    case.head = from;
    for (at, raw) in lines.iter().enumerate().skip(from).filter(|(_, raw)| !raw.trim().is_empty()) {
        let Some((top, said)) = Top::said(raw) else { break };
        case.head = at + 1;
        case.top.entry(top).or_default().push(at);
        let plainly = plain(said).replace('`', "");
        match top {
            Top::Case => case.name = page_name(&plainly),
            Top::Type => case.about.sort = plainly,
            Top::Part => case.about.part = plainly,
            Top::About => case.about.who = plainly,
            Top::Page => case.about.pages = pages_said(said),
        }
    }
    case.body = case.head..lines.len();
    let plan = plan::read(&alone(&lines, &case.body));
    let steps = plan.steps().map(|step| step.lines.start).min().unwrap_or(lines.len());
    case.text = lines[case.body.start..steps.max(case.body.start)].join("\n").trim().to_string();
    case.steps = plan.sections.into_iter().flat_map(|section| section.steps).collect();
    case
}

/// The text with this on the line for it. Without words the line goes, and one that isn't there yet comes after the ones
/// before it.
pub(crate) fn with(text: &str, top: Top, said: &str) -> String {
    let case = read(text);
    let mut lines: Vec<String> = lines_of(text).into_iter().map(str::to_string).collect();
    let new = (!said.is_empty()).then(|| format!("{} {said}", top.name()));
    let places = case.top.get(&top).cloned().unwrap_or_default();
    for at in places.iter().skip(usize::from(new.is_some())).rev() {
        lines.remove(*at);
    }
    match (new, places.first()) {
        (Some(new), Some(at)) => lines[*at] = new,
        (Some(new), None) => {
            let before = case.top.iter().filter(|(other, _)| **other < top).filter_map(|(_, places)| places.last());
            let first = || case.top.values().flatten().min().copied().unwrap_or(case.head);
            lines.insert(before.max().map_or_else(first, |at| at + 1), new);
        }
        (None, _) => {}
    }
    lines.join("\n") + "\n"
}

/// All of these on their lines.
pub(crate) fn labelled(text: &str, about: &About) -> String {
    let pages = about.pages.join(", ");
    let all = [(Top::Type, &about.sort), (Top::Part, &about.part), (Top::About, &about.who), (Top::Page, &pages)];
    all.into_iter().fold(text.to_string(), |text, (top, said)| with(&text, top, said))
}

impl Case {
    /// What one of its steps goes by in a test plan.
    pub(crate) fn key_in_a_plan(&self, step: &Step) -> String {
        normal(&format!("{}/{}", self.name, step.key))
    }

    /// It as a part of a test plan. Each step says which page it's about, and is known there by the case's name and its own.
    pub(crate) fn as_section(&self, text: &str, about: &About) -> String {
        let lines = lines_of(text);
        let is_code = fenced(&lines);
        let page = about.pages.first();
        let mut words = format!("## {}\n{} {}\n\n", self.title, Top::Case.name(), self.name);
        for at in self.body.clone().skip_while(|at| lines[*at].trim().is_empty()) {
            let raw = lines[at].trim_end();
            let Some(step) = self.steps.iter().find(|step| step.lines.contains(&at)) else {
                let _ = writeln!(words, "{raw}");
                continue;
            };
            // An id can't be there, and a command can have the same in it.
            let bare = if is_code[at] || is_run(raw) { raw.to_string() } else { own_id(raw).0 };
            let _ = write!(words, "{bare}");
            if at == step.lines.start {
                let _ = write!(words, " [id: {}/{}]", self.name, step.key);
                if let Some(page) = page.filter(|_| step.page.is_empty()) {
                    let _ = write!(words, " [page: {page}]");
                }
            }
            words.push('\n');
        }
        words.trim_end().to_string() + "\n"
    }
}

/// All of what's on this line is a command for a terminal.
pub(crate) fn is_run(raw: &str) -> bool {
    let (Line::Bullet(said) | Line::Words(said)) = line(raw) else { return false };
    matches!(part(said), Some((What::Run, _)))
}

/// What an AI wrote about a test case, with these steps of a plan under it. Each keeps what it's called there.
pub(crate) fn of_steps(top: &str, steps: &[String]) -> String {
    format!("{}\n\n{}\n", top.trim_end(), steps.join("\n"))
}

#[cfg(test)]
#[path = "case_form_tests.rs"]
mod tests;
