//! The lines about a test plan itself, over its steps: its title, its git branch, the version of the app to test, and why
//! it can't be tested yet.

use std::collections::BTreeMap;
use std::ops::Range;

use crate::plan::{Plan, plain};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum About {
    Title,
    Branch,
    Version,
    NotReady,
}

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
        }
    }

    pub(crate) fn of(self, plan: &Plan) -> &str {
        match self {
            Self::Title => &plan.title,
            Self::Branch => &plan.branch,
            Self::Version => &plan.version,
            Self::NotReady => &plan.not_ready,
        }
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
        _ => return None,
    };
    let value = value.trim();
    let fits = about == About::NotReady || !value.contains(char::is_whitespace);
    (!value.is_empty() && fits).then(|| (about, value.to_string()))
}
