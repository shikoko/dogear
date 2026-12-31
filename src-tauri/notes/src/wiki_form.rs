//! A page of a project's wiki, as it's read from the Markdown that an AI wrote: what a thing in the app is, how it works, and
//! buttons to try it. It's read kindly, as a test plan is: what isn't understood is still shown, as words.
//!
//! The steps in "How it goes" are read by the same code as a plan's (plan.rs). "Quick actions" is in wiki_actions.rs.

use std::collections::BTreeMap;
use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::plan::{self, Line, line, plain};
use crate::wiki_actions::{Action, actions_in};
use crate::wiki_links::{links_in, page_name};

/// The lines about the page itself, under its title.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum Top {
    Page,
    Kind,
    Version,
    Where,
    Changed,
    /// The only one there can be several of.
    Picture,
}

impl Top {
    /// In the order they're written in.
    pub(crate) const ALL: [Self; 6] =
        [Self::Page, Self::Kind, Self::Version, Self::Where, Self::Changed, Self::Picture];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Page => "Page:",
            Self::Kind => "Kind:",
            Self::Version => "Version:",
            Self::Where => "Where:",
            Self::Changed => "Changed:",
            Self::Picture => "Picture:",
        }
    }

    /// "Kind: Things to build" is the kind, and gives what's after the colon.
    pub(crate) fn said(raw: &str) -> Option<(Self, &str)> {
        let words = raw.trim().trim_start_matches('*');
        Self::ALL.into_iter().find_map(|top| {
            let name = words.get(..top.name().len()).filter(|start| start.eq_ignore_ascii_case(top.name()))?;
            Some((top, words[name.len()..].trim_start_matches('*').trim()))
        })
    }
}

/// What a section is for, by its heading. Every other heading is the project's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum What {
    #[default]
    Words,
    /// "How it goes": steps as a test plan has them.
    Steps,
    /// "Quick actions": buttons.
    Actions,
    /// "Leads to": the pages that come after this one.
    Leads,
}

impl What {
    fn of(heading: &str) -> Self {
        match heading.to_lowercase().as_str() {
            "how it goes" => Self::Steps,
            "quick actions" => Self::Actions,
            "leads to" => Self::Leads,
            _ => Self::Words,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Section {
    pub name: String,
    pub what: What,
    /// What's under the heading, as it was written. Empty for steps and actions that were understood.
    pub text: String,
    /// The steps, in the parts that smaller headings make of them.
    pub steps: Vec<plan::Section>,
    pub actions: Vec<Action>,
    /// From its heading to the line before the next one.
    #[serde(skip)]
    pub(crate) lines: Range<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Picture {
    /// Its name in the wiki's `pictures`. In a page that's only just sent, it can be the full path of one.
    pub file: String,
    /// What it shows.
    pub words: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Page {
    /// What `Page:` says. It never changes, and links go by it.
    pub name: String,
    pub title: String,
    /// What it's grouped by: a word of the project's own.
    pub kind: String,
    /// The app's version that it's about, as the app says it.
    pub version: String,
    /// Where it is in the app, with commas between several places.
    #[serde(rename = "where")]
    pub place: String,
    /// What's different since the page before.
    pub changed: String,
    pub pictures: Vec<Picture>,
    /// What's over the first heading, as it was written.
    pub about: String,
    pub sections: Vec<Section>,
    /// The names of the pages it links to, once each.
    pub links: Vec<String>,
    /// Where the lines about the page are, from 0.
    #[serde(skip)]
    pub(crate) top: BTreeMap<Top, Vec<usize>>,
    /// The lines over the first heading that aren't about the page.
    #[serde(skip)]
    pub(crate) about_lines: Range<usize>,
}

impl Page {
    /// Nothing says what comes after it, so in the app it can be a dead end.
    pub fn is_dead_end(&self) -> bool {
        !self.sections.iter().any(|section| section.what == What::Leads && !section.text.is_empty())
    }

    pub fn actions(&self) -> impl Iterator<Item = &Action> {
        self.sections.iter().flat_map(|section| &section.actions)
    }

    /// Whether it has a "How it goes" with something in it to test.
    pub fn has_steps(&self) -> bool {
        self.sections.iter().flat_map(|section| &section.steps).any(|part| !part.steps.is_empty())
    }
}

/// The lines without a byte order mark, which PowerShell starts files with.
pub(crate) fn lines_of(text: &str) -> Vec<&str> {
    text.trim_start_matches('\u{feff}').lines().collect()
}

/// Which lines are inside a block of code, with the marks around it.
pub(crate) fn fenced(lines: &[&str]) -> Vec<bool> {
    let mut inside = false;
    let is_fenced = lines.iter().map(|raw| {
        let is_mark = raw.trim_start().starts_with("```");
        inside ^= is_mark;
        inside || is_mark
    });
    is_fenced.collect()
}

pub fn read(text: &str) -> Page {
    let lines = lines_of(text);
    let is_code = fenced(&lines);
    let mut page = Page::default();
    let heading = |at: usize| match line(lines[at]) {
        Line::Heading(level @ 1..=2, words) if !is_code[at] => Some((level, words)),
        _ => None,
    };
    let mut headings: Vec<usize> = (0..lines.len()).filter(|at| heading(*at).is_some()).collect();
    // The first one is the title, unless something came before it.
    let first = lines.iter().position(|raw| !raw.trim().is_empty());
    let mut from = 0;
    if let Some(at) =
        headings.first().copied().filter(|at| Some(*at) == first && heading(*at).is_some_and(|it| it.0 == 1))
    {
        page.title = heading(at).map(|(_, words)| plain(words)).unwrap_or_default();
        headings.remove(0);
        from = at + 1;
    }
    let to = headings.first().copied().unwrap_or(lines.len());
    let words = top(&mut page, &lines, from..to);
    page.about = lines[words.clone()].join("\n").trim().to_string();
    page.about_lines = words;
    for (number, at) in headings.iter().copied().enumerate() {
        let end = headings.get(number + 1).copied().unwrap_or(lines.len());
        let name = heading(at).map(|(_, words)| plain(words)).unwrap_or_default();
        page.sections.push(section(&lines, name.trim_end_matches(':').trim(), at..end));
    }
    page.links = links_in(&lines);
    page
}

/// Reads the lines about the page, and gives the ones after them. Empty lines can be between them.
fn top(page: &mut Page, lines: &[&str], all: Range<usize>) -> Range<usize> {
    let mut words = all.start;
    for at in all.clone() {
        if lines[at].trim().is_empty() {
            continue;
        }
        let Some((which, said)) = Top::said(lines[at]) else { break };
        words = at + 1;
        page.top.entry(which).or_default().push(at);
        let said_plainly = || plain(said).replace('`', "");
        match which {
            Top::Page => page.name = page_name(&said_plainly()),
            Top::Kind => page.kind = said_plainly(),
            Top::Version => page.version = said_plainly(),
            Top::Where => page.place = said_plainly(),
            Top::Changed => page.changed = said.into(),
            Top::Picture => page.pictures.push(picture(said)),
        }
    }
    words..all.end
}

fn section(lines: &[&str], name: &str, at: Range<usize>) -> Section {
    let what = What::of(name);
    let under = at.start + 1..at.end;
    let mut section = Section { name: name.into(), what, lines: at, ..Section::default() };
    let text = lines[under.clone()].join("\n").trim().to_string();
    match what {
        What::Steps => section.steps = plan::read(&alone(lines, &under)).sections,
        What::Actions => section.actions = actions_in(lines, under),
        What::Words | What::Leads => {}
    }
    if section.steps.is_empty() && section.actions.is_empty() {
        section.text = text;
    }
    section
}

/// Only these lines, each still at its own number.
pub(crate) fn alone(lines: &[&str], which: &Range<usize>) -> String {
    let kept = lines.iter().enumerate().take(which.end).map(|(at, raw)| if which.contains(&at) { raw } else { "" });
    kept.collect::<Vec<_>>().join("\n")
}

const ENDINGS: [&str; 4] = [".png", ".jpg", ".jpeg", ".webp"];

/// "windmill.jpg: Built, with its sails up". A full path can have a colon of its own, so the name goes to its ending.
pub(crate) fn picture(said: &str) -> Picture {
    let said = said.trim();
    let lower = said.to_ascii_lowercase();
    let after = |ending: &&str| {
        let ends = lower.match_indices(*ending).map(|(at, it)| at + it.len());
        ends.into_iter()
            .find(|end| matches!(said[*end..].trim_start_matches(['`', '"']).chars().next(), None | Some(':' | ' ')))
    };
    let Some(end) = ENDINGS.iter().filter_map(after).min() else {
        return Picture { file: String::new(), words: said.into() };
    };
    let file = said[..end].trim_matches(['`', '"', ' ']).to_string();
    let words = said[end..].trim_start_matches(['`', '"', ' ']).trim_start_matches(':').trim();
    Picture { file, words: plain(words) }
}

#[cfg(test)]
#[path = "wiki_form_tests.rs"]
mod tests;
