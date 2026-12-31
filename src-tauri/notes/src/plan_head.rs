//! The lines about a test plan itself, over its steps: its title, its git branch, the version of the app to test, which round
//! of testing it belongs to, who tests it, and why it can't be tested yet.

use std::collections::BTreeMap;
use std::ops::Range;

use crate::plan::{Line, Plan, line, plain};
use crate::plan_check::Mistake;
use crate::wiki_links::{page_said, wrong_name};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum About {
    Title,
    Branch,
    Version,
    NotReady,
    /// The round it belongs to, by its name.
    Round,
    /// Its place in that, from 1.
    Order,
    /// The plans that replace it, so it's in the archive (plan_archive.rs).
    Newer,
    /// Who tests it in a shared project: someone's name, or everyone (plan_testers.rs).
    For,
    /// The page of the wiki that it's about.
    Page,
}

/// Between the names of plans, as no file can have this in its name. A comma can be in one.
pub(crate) const BETWEEN: &str = " | ";

/// Which line each of them is on, from 0.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Head(BTreeMap<About, usize>);

impl Head {
    pub(crate) fn found(&mut self, about: About, line: usize) {
        self.0.insert(about, line);
    }

    /// The line it's on. Without one it's empty, and is where that line would go.
    pub(crate) fn place(&self, about: About) -> Range<usize> {
        match self.0.get(&about) {
            Some(line) => *line..line + 1,
            None if about == About::Title => 0..0,
            None => self.end()..self.end(),
        }
    }

    /// The line after the last of them.
    pub(crate) fn end(&self) -> usize {
        self.0.values().max().map_or(0, |line| line + 1)
    }
}

impl About {
    /// The whole line.
    pub(crate) fn line(self, value: &str) -> String {
        match self {
            Self::Title => format!("# {value}"),
            Self::Branch => format!("Branch: {value}"),
            Self::Version => format!("Version: {value}"),
            Self::NotReady => format!("Not ready: {value}"),
            Self::Round => format!("Round: {value}"),
            Self::Order => format!("Order: {value}"),
            Self::Newer => format!("Replaced by: {value}"),
            Self::For => format!("For: {value}"),
            Self::Page => format!("Page: {value}"),
        }
    }

    pub(crate) fn of(self, plan: &Plan) -> String {
        match self {
            Self::Title => plan.title.clone(),
            Self::Branch => plan.branch.clone(),
            Self::Version => plan.version.clone(),
            Self::NotReady => plan.not_ready.clone(),
            Self::Round => plan.round.clone(),
            Self::Order => plan.order.map(|order| order.to_string()).unwrap_or_default(),
            Self::Newer => plan.newer.join(BETWEEN),
            Self::For => plan.meant_for.clone(),
            Self::Page => plan.page.clone(),
        }
    }

    pub(crate) const ALL: [Self; 9] = [
        Self::Title,
        Self::Branch,
        Self::Version,
        Self::NotReady,
        Self::Round,
        Self::Order,
        Self::Newer,
        Self::For,
        Self::Page,
    ];

    /// Only right under the title, as a plan can have a step or a section that says such a thing.
    pub(crate) fn is_under_the_title(self) -> bool {
        matches!(self, Self::Round | Self::Order | Self::Newer | Self::For | Self::Page)
    }
}

/// What a line like "Branch: fix/a" or "Version: 0.4.12" says, however it's marked.
pub(crate) fn said(words: &str) -> Option<(About, String)> {
    let words = plain(words).replace('`', "");
    let (name, value) = words.split_once(':')?;
    let about = match name.trim().to_lowercase().as_str() {
        "branch" | "git branch" => About::Branch,
        "version" | "build version" => About::Version,
        "not ready" => About::NotReady,
        "round" => About::Round,
        "order" => About::Order,
        "replaced by" => About::Newer,
        "for" => About::For,
        "page" => About::Page,
        _ => return None,
    };
    let value = value.trim();
    let fits = match about {
        About::Round | About::NotReady | About::Newer | About::For => true,
        About::Order => order_in(value).is_some(),
        About::Page => wrong_name(&page_said(value)).is_none(),
        _ => !value.contains(char::is_whitespace),
    };
    (!value.is_empty() && fits).then(|| (about, value.to_string()))
}

/// A place in a round.
pub(crate) fn order_in(words: &str) -> Option<u32> {
    words.parse().ok().filter(|order| (1..1000).contains(order))
}

/// What's wrong in the lines about the round. They're under the title.
pub(crate) fn mistakes(plan: &Plan, text: &str) -> Vec<Mistake> {
    let is_top = |raw: &str| matches!(line(raw), Line::Words(_) | Line::Heading(1, _));
    let wrong = |raw: &str| {
        let words = plain(raw);
        let (name, value) = words.split_once(':')?;
        match (name.trim().to_lowercase().as_str(), value.trim()) {
            ("round", "") => Some("Write the round's name after \"Round:\", or leave the line out."),
            ("order", value) if order_in(value).is_none() => {
                Some("Write only a number from 1 after \"Order:\": the plan's place in its round.")
            }
            ("page", value) if wrong_name(&page_said(value)).is_some() => Some(
                "Write only the wiki page's own name after \"Page:\", as `list_pages` gives it, or leave the line out.",
            ),
            _ => None,
        }
    };
    let top = text.lines().enumerate().take_while(|(_, raw)| is_top(raw));
    let mut found: Vec<_> =
        top.filter_map(|(at, raw)| Some(Mistake { line: at + 1, words: wrong(raw)?.into() })).collect();
    let lost = match (plan.round.is_empty(), plan.order) {
        (false, None) => (About::Round, "Say with `Order:` which place this plan has in the round, like `Order: 3`."),
        (true, Some(_)) => {
            (About::Order, "Say with `Round:` which round this is the place in, like `Round: The big build`.")
        }
        _ => return found,
    };
    if found.is_empty() {
        found.push(Mistake { line: plan.head.place(lost.0).start + 1, words: lost.1.into() });
    }
    found
}
