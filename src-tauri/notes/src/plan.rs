//! A test plan, as it's read from the Markdown your coding agent wrote, or from what you pasted. It's read kindly:
//! whatever isn't understood is still shown, as words.

use std::ops::Range;

use serde::Serialize;

use crate::case_form::Top;
use crate::plan_buttons;
use crate::plan_commit;
use crate::plan_head::{About, BETWEEN, Head, order_in, said};
use crate::plan_keys;
use crate::plan_lines::has_command;
use crate::plan_parts::{Part, What, part};
use crate::plan_step::understood;
use crate::plan_ways::{self, Only};
use crate::wiki_links::{page_name, page_said};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Something to do or to look at.
    #[default]
    Step,
    /// Tell the agent how it went before you go on.
    Stop,
    /// A question to answer.
    Ask,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Step {
    /// Stays the same when the plan is written again with this step in it (plan_keys.rs).
    pub key: String,
    /// What the agent calls it, so that it can change its words. Empty if it goes by its words.
    #[serde(skip)]
    pub id: String,
    /// Other keys it had before, or can have had.
    pub was: Vec<String>,
    /// If it's one of several, for a note each: what they went by when they were still one step.
    #[serde(skip)]
    pub whole: Vec<String>,
    pub kind: Kind,
    /// Commands in the middle of a sentence are still in it, between backticks.
    pub text: String,
    /// What to call it, if parts of it were found in its words. Empty if its words are fine as they are.
    pub title: String,
    /// What there is to copy, in order, that isn't in one of its parts.
    pub commands: Vec<String>,
    /// What it takes, in the order it happens.
    pub parts: Vec<Part>,
    /// Without words, it goes by its commands. These are the ones it had before the places were taken out (plan_there.rs).
    #[serde(skip)]
    pub bare: Vec<String>,
    /// The folder of the note it checks.
    pub note: String,
    /// The page of the wiki that it's about, if it says one of its own.
    pub page: String,
    /// A step that checks several notes is one step for each. Which of them this is, from 1, and how many there are. Both
    /// are 0 for any other step.
    pub turn: usize,
    pub of: usize,
    /// Why it has to be tested again, as the agent wrote it. New words open the step again.
    pub again: String,
    /// What you answer with Yes or No once you've done it. Other steps can depend on that (plan_ways.rs).
    pub asks: String,
    /// What a test run asks you before it starts, as the step changes something that you could mind (test_run_steps.rs).
    pub sure: String,
    /// It changes the project's git for everyone, so it's only for whoever does git (plan_commit.rs).
    pub git: bool,
    /// It's only for one answer to another step.
    pub only: Option<Only>,
    /// The answer that its words say it's for, whether or not a step before it asks something.
    #[serde(skip)]
    pub when: Option<bool>,
    /// The lines it's written on, from 0. Steps that come from the same item have the same.
    #[serde(skip)]
    pub lines: Range<usize>,
}

impl Step {
    /// Its words. Without any, its commands, or the first thing to do.
    pub fn in_words(&self, between: &str) -> String {
        let commands = self.commands.join(between);
        let first =
            self.parts.iter().flat_map(|part| [part.text.clone(), part.menu.join(" > "), part.commands.join(between)]);
        [self.text.clone(), self.bare.join(between), commands]
            .into_iter()
            .chain(first)
            .find(|words| !words.is_empty())
            .unwrap_or_default()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Section {
    pub name: String,
    /// The name of the test case that it is, if Dogear made it of one (case_sets.rs).
    pub case: String,
    /// Sentences that aren't steps.
    pub about: String,
    pub steps: Vec<Step>,
    /// From its heading to its last sentence that isn't a step.
    #[serde(skip)]
    pub lines: Range<usize>,
    /// The lines with those sentences.
    #[serde(skip)]
    pub about_lines: Vec<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Plan {
    pub title: String,
    pub branch: String,
    /// The version of the app to test, as the app says it.
    pub version: String,
    /// Why it can't be tested yet (plan_ready.rs). Empty if it can.
    #[serde(rename = "notReady")]
    pub not_ready: String,
    /// The round of testing it belongs to, if there are several plans for that, and its place in it.
    pub round: String,
    #[serde(skip)]
    pub order: Option<u32>,
    /// The names of the plans that replace it.
    pub newer: Vec<String>,
    /// Who tests it, in the agent's words (plan_testers.rs).
    #[serde(skip)]
    pub meant_for: String,
    /// The page of the wiki that it's about, by its name (wiki.rs).
    pub page: String,
    pub sections: Vec<Section>,
    /// Where the lines about the plan itself are.
    #[serde(skip)]
    pub head: Head,
}

impl Section {
    pub(crate) fn is_empty(&self) -> bool {
        self.steps.is_empty() && self.about.is_empty()
    }
}

impl Plan {
    pub fn steps(&self) -> impl DoubleEndedIterator<Item = &Step> {
        self.sections.iter().flat_map(|section| &section.steps)
    }
}

/// A line that isn't empty, by what it starts with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Line<'a> {
    Heading(usize, &'a str),
    Bullet(&'a str),
    Numbered(&'a str),
    Words(&'a str),
}

pub(crate) fn line(text: &str) -> Line<'_> {
    let text = text.trim();
    let level = text.bytes().take_while(|byte| *byte == b'#').count();
    if let Some(words) = text.get(level..).filter(|_| (1..=6).contains(&level)).and_then(|it| it.strip_prefix(' ')) {
        return Line::Heading(level, words.trim_end_matches('#').trim());
    }
    if let Some(words) = ["- ", "* ", "+ ", "• ", "– "].iter().find_map(|mark| text.strip_prefix(mark)) {
        let words = words.trim_start();
        let unticked = ["[ ]", "[x]", "[X]"].iter().find_map(|tick| words.strip_prefix(tick));
        return Line::Bullet(unticked.unwrap_or(words).trim_start());
    }
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=3).contains(&digits)
        && let Some(words) = text[digits..].strip_prefix(". ").or_else(|| text[digits..].strip_prefix(") "))
    {
        return Line::Numbered(words.trim_start());
    }
    Line::Words(text)
}

/// Reads a plan. One without any steps in it has none.
pub fn read(text: &str) -> Plan {
    let mut plan = read_all(text);
    // A heading with nothing under it, as "5. The walk" is just before "Start".
    plan.sections.retain(|section| !section.is_empty());
    plan
}

/// The same, with the headings that have nothing under them.
pub(crate) fn read_all(text: &str) -> Plan {
    let mut reading = Reading::default();
    // PowerShell starts files with an invisible mark.
    let lines: Vec<&str> = text.trim_start_matches('\u{feff}').lines().collect();
    // Where a block of code starts, and what's in it.
    let mut fence: Option<(usize, Vec<&str>)> = None;
    for (at, raw) in lines.iter().enumerate() {
        reading.at = at;
        if raw.trim_start().starts_with("```") {
            match fence.take() {
                Some((from, code)) => reading.command(&code.join("\n"), from),
                None => fence = Some((at, Vec::new())),
            }
        } else if let Some((_, code)) = &mut fence {
            code.push(raw.trim());
        } else if raw.trim().is_empty() {
            reading.joined = false;
        } else {
            let indented = raw.starts_with([' ', '\t']);
            reading.line(line(raw), indented, &lines[at + 1..]);
        }
    }
    // A plan that ends in the middle of one.
    if let Some((from, code)) = fence {
        reading.command(&code.join("\n"), from);
    }
    reading.finish()
}

#[derive(Default)]
struct Reading {
    plan: Plan,
    /// The line it's at.
    at: usize,
    /// The line before belongs to a step, so words right after it do too.
    joined: bool,
    /// The line before is in the step's last part, and not in its own words.
    in_part: bool,
}

impl Reading {
    fn line(&mut self, line: Line, indented: bool, after: &[&str]) {
        let at = self.at;
        if let Line::Bullet(words) | Line::Words(words) = line
            && let Some((what, said)) = part(words)
            && (indented || (self.joined && matches!(line, Line::Words(_))))
            && let Some(step) = self.last_step()
        {
            step.parts.push(Part::new(what, said));
            step.lines.end = at + 1;
            (self.joined, self.in_part) = (true, true);
            return;
        }
        match line {
            // The title, unless something came before it.
            Line::Heading(1, words) if self.plan.title.is_empty() && self.plan.sections.is_empty() => {
                self.plan.title = plain(words);
                self.plan.head.found(About::Title, self.at);
            }
            Line::Heading(_, words) => self.section(words),
            Line::Numbered(words) if starts_a_section(after) => self.section(words),
            Line::Bullet(words) | Line::Numbered(words) => {
                if !self.is_about_the_plan(words, true) {
                    self.step(words);
                }
            }
            Line::Words(words) => self.words(words, indented, after),
        }
    }

    /// "Branch: fix/a", "Version: 0.4.12" and "Not ready: a fix is being merged", before the first step. "Round: The big
    /// build" and others are only under the title.
    fn is_about_the_plan(&mut self, words: &str, is_item: bool) -> bool {
        if self.plan.steps().next().is_some() {
            return false;
        }
        let Some((about, value)) = said(words) else { return false };
        let under_the_title = !is_item && self.plan.sections.iter().all(|section| section.name.is_empty());
        if about.is_under_the_title() && !under_the_title {
            return false;
        }
        self.plan.head.found(about, self.at);
        match about {
            About::Title => self.plan.title = value,
            About::Branch => self.plan.branch = value,
            About::Version => self.plan.version = value,
            About::NotReady => self.plan.not_ready = value,
            About::Round => self.plan.round = value,
            About::Order => self.plan.order = order_in(&value),
            About::For => self.plan.meant_for = value,
            About::Page => self.plan.page = page_said(&value),
            About::Newer => {
                let names = value.split(BETWEEN.trim()).map(|name| name.trim().to_string());
                self.plan.newer = names.filter(|name| !name.is_empty()).collect();
            }
        }
        true
    }

    /// "Case: buy-a-loaf", right under a heading.
    fn is_a_case(&mut self, words: &str) -> bool {
        let Some((Top::Case, name)) = Top::said(words) else { return false };
        let is_under = |section: &&mut Section| {
            !section.name.is_empty() && section.case.is_empty() && section.is_empty() && !name.is_empty()
        };
        let section = self.plan.sections.last_mut().filter(is_under);
        section.map(|section| section.case = page_name(name)).is_some()
    }

    fn words(&mut self, words: &str, indented: bool, after: &[&str]) {
        let goes_on = self.joined || indented;
        if self.is_about_the_plan(words, false) || self.is_a_case(words) {
            self.joined = false;
        } else if goes_on && self.last_step().is_some() {
            self.go_on(words);
        } else if !words.ends_with(['.', '!']) && has_items(after) {
            self.section(words);
        } else {
            let at = self.at;
            let section = self.last_section();
            section.lines.end = at + 1;
            section.about_lines.push(at);
            section.about = format!("{}\n{}", section.about, plain(words)).trim().to_string();
        }
    }

    /// The step's last line goes on. Not into a command to run or to go there, or what it needs: that's only what's on its own
    /// line.
    fn go_on(&mut self, words: &str) {
        let (in_part, at) = (self.in_part, self.at);
        let Some(step) = self.last_step() else { return };
        step.lines.end = at + 1;
        let is_whole =
            |what: What| matches!(what, What::Run | What::There | What::Needs | What::Check) || has_command(what);
        if in_part && step.parts.last().is_some_and(|part| is_whole(part.what)) {
            step.parts.push(Part::default());
        }
        let line = step.parts.last_mut().filter(|_| in_part).map_or(&mut step.text, |part| &mut part.text);
        *line += &format!(" {words}");
        self.joined = true;
    }

    fn section(&mut self, words: &str) {
        let name = plain(words).trim_end_matches(':').trim().to_string();
        self.plan.sections.push(Section { name, lines: self.at..self.at + 1, ..Section::default() });
        self.joined = false;
    }

    fn step(&mut self, words: &str) {
        let lines = self.at..self.at + 1;
        self.last_section().steps.push(Step { text: words.to_string(), lines, ..Step::default() });
        (self.joined, self.in_part) = (true, false);
    }

    /// A block of code belongs to the step before it, or to the last thing to do in it. `from` is where it starts.
    fn command(&mut self, code: &str, from: usize) {
        let code = code.trim().to_string();
        if !code.is_empty() {
            if self.last_step().is_none() {
                self.step("");
                self.last_step().into_iter().for_each(|step| step.lines.start = from);
            }
            let (in_part, at) = (self.in_part, self.at);
            if let Some(step) = self.last_step() {
                step.lines.end = at + 1;
                let act = step.parts.last_mut().filter(|part| in_part && part.what == What::Do);
                act.map_or(&mut step.commands, |part| &mut part.commands).push(code);
            }
        }
        self.joined = false;
    }

    fn last_section(&mut self) -> &mut Section {
        if self.plan.sections.is_empty() {
            self.plan.sections.push(Section { lines: self.at..self.at, ..Section::default() });
        }
        let last = self.plan.sections.len() - 1;
        &mut self.plan.sections[last]
    }

    fn last_step(&mut self) -> Option<&mut Step> {
        self.plan.sections.last_mut()?.steps.last_mut()
    }

    /// Now that every step has all its words, finds what's in them.
    fn finish(mut self) -> Plan {
        for section in &mut self.plan.sections {
            let asks = is_questions(&section.name);
            let steps = std::mem::take(&mut section.steps);
            section.steps = steps.into_iter().flat_map(|step| understood(step, asks)).collect();
        }
        let ways = plan_ways::find(&mut self.plan);
        plan_keys::give(&mut self.plan);
        plan_ways::tie(&mut self.plan, &ways);
        for step in self.plan.sections.iter_mut().flat_map(|section| &mut section.steps) {
            step.git = plan_commit::is_for_git(step);
        }
        plan_buttons::tidy(&mut self.plan);
        self.plan
    }
}

/// A list comes next, so the words before it are its heading.
fn has_items(after: &[&str]) -> bool {
    let next = after.iter().position(|raw| !raw.trim().is_empty());
    next.is_some_and(|at| match line(after[at]) {
        Line::Bullet(_) => true,
        Line::Numbered(_) => !starts_a_section(&after[at + 1..]),
        _ => false,
    })
}

/// "1. Build" with bullets under it is a section, and "1. Is it too dark?" is an item.
fn starts_a_section(after: &[&str]) -> bool {
    let mut next = after.iter().filter(|raw| !raw.trim().is_empty()).map(|raw| line(raw));
    match next.next() {
        Some(Line::Bullet(_)) => true,
        // A heading of its own, right under this one.
        Some(Line::Words(_)) => matches!(next.next(), Some(Line::Bullet(_))),
        _ => false,
    }
}

fn is_questions(name: &str) -> bool {
    let name = name.to_lowercase();
    ["question", "hear from you", "your answer", "your opinion", "what you think"].iter().any(|it| name.contains(it))
}

/// Without Markdown's marks for bold and links. What's between backticks stays as it is.
pub(crate) fn plain(words: &str) -> String {
    let mut parts: Vec<String> = words.trim().split('`').map(str::to_string).collect();
    for part in parts.iter_mut().step_by(2) {
        *part = without_links(&part.replace("**", "").replace("__", ""));
    }
    parts.join("`").trim().to_string()
}

/// "[words](address)" is only the words.
fn without_links(words: &str) -> String {
    let Some(middle) = words.find("](") else { return words.to_string() };
    let (Some(open), Some(close)) = (words[..middle].rfind('['), words[middle..].find(')')) else {
        return words.to_string();
    };
    format!("{}{}{}", &words[..open], &words[open + 1..middle], without_links(&words[middle + close + 1..]))
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
