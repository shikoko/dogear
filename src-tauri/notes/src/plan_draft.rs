//! A test plan's text while single steps of it change. Every line knows which change wrote it, and a change that would make
//! something else of another step isn't taken.

use std::ops::Range;

use crate::plan::{self, Line, Plan, Section, Step, line, plain};
use crate::plan_head::About;

pub(crate) struct Draft {
    lines: Vec<Written>,
    /// What its lines end with.
    ending: &'static str,
    pub(crate) plan: Plan,
}

#[derive(Clone)]
struct Written {
    text: String,
    /// The change that wrote it, and which line of its step this is, both from 0. None if it was there.
    by: Option<(usize, usize)>,
    /// The heading of a section that a change took the last step out of.
    empty: bool,
}

fn read(lines: &[Written]) -> Plan {
    plan::read_all(&lines.iter().map(|line| line.text.as_str()).collect::<Vec<_>>().join("\n"))
}

/// The steps outside of these lines, each with its heading.
fn others(plan: &Plan, lines: &[Written], but: &Range<usize>) -> Vec<(String, String)> {
    let steps = plan.sections.iter().flat_map(|section| section.steps.iter().map(|step| (&section.name, &step.lines)));
    let text = |at: &Range<usize>| lines[at.clone()].iter().map(|line| line.text.as_str()).collect::<Vec<_>>();
    steps.filter(|(_, at)| !but.contains(&at.start)).map(|(name, at)| (name.clone(), text(at).join("\n"))).collect()
}

/// What it says about itself, and each section's name with the sentences in it.
fn said(plan: &Plan) -> ([String; 8], Vec<(String, String)>) {
    let about = About::ALL.map(|about| about.of(plan));
    (about, plan.sections.iter().map(|section| (section.name.clone(), section.about.clone())).collect())
}

impl Draft {
    pub(crate) fn new(text: &str) -> Self {
        let text = text.trim_start_matches('\u{feff}');
        let ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let lines: Vec<_> = text.lines().map(|line| Written { text: line.into(), by: None, empty: false }).collect();
        Self { plan: read(&lines), ending, lines }
    }

    pub(crate) fn text(&self) -> String {
        self.lines.iter().flat_map(|line| [line.text.as_str(), self.ending]).collect()
    }

    /// The step as it's written on these lines.
    pub(crate) fn text_of(&self, lines: &Range<usize>) -> String {
        self.lines[lines.clone()].iter().map(|line| line.text.as_str()).collect::<Vec<_>>().join("\n")
    }

    /// The change that wrote this line, and which line of its step it is.
    pub(crate) fn by(&self, line: usize) -> Option<(usize, usize)> {
        self.lines.get(line).and_then(|line| line.by)
    }

    /// Puts a step there, with the marks of the list it goes into: `beside` is a line of that. `step` is its text, `new` is
    /// what was read in it, and `marks` go at the end of its first line. False if that can't be done.
    pub(crate) fn put_step(
        &mut self,
        by: usize,
        place: Range<usize>,
        beside: usize,
        (step, new): (&str, &Step),
        marks: &str,
    ) -> bool {
        let beside = self.lines[beside].text.trim_end();
        let start = match line(beside) {
            // Beside these, an item without a number would make headings of them.
            Line::Numbered(words) => &beside[..beside.len() - words.len()],
            _ => "- ",
        };
        let own = step.lines().enumerate().skip(new.lines.start).take(new.lines.len());
        let written = own.map(|(number, text)| {
            let text = match line(text) {
                Line::Bullet(words) | Line::Numbered(words) if number == new.lines.start => {
                    format!("{start}{words}{marks}")
                }
                _ => text.trim_end().to_string(),
            };
            Written { text, by: Some((by, number)), empty: false }
        });
        let written = written.collect();
        self.put(place, written, true)
    }

    /// Puts the line with the title, the version or another of these there.
    pub(crate) fn put_about(&mut self, by: usize, about: About, value: &str) -> bool {
        let line = Written { text: about.line(value), by: Some((by, 0)), empty: false };
        self.put(self.plan.head.place(about), vec![line], false)
    }

    /// Takes a line about the plan itself out, if it's there.
    pub(crate) fn take_about(&mut self, about: About) -> bool {
        let place = self.plan.head.place(about);
        place.is_empty() || self.put(self.with_blank(place), Vec::new(), false)
    }

    /// Puts these sentences under a section's heading, or under the title, instead of the ones there. False if they'd be
    /// read as something else, or something else would be read in another way.
    pub(crate) fn put_text(&mut self, by: usize, section: Option<usize>, text: &str) -> bool {
        let old = section.or_else(|| self.plan.sections.iter().position(|it| it.name.is_empty()));
        let old = old.map(|at| &self.plan.sections[at]);
        let gone = old.map_or(&[][..], |section| &section.about_lines);
        let steps = old.and_then(|section| section.steps.first()).map_or(usize::MAX, |step| step.lines.start);
        let under = section.map_or(self.plan.head.end(), |at| self.plan.sections[at].lines.start + 1);
        let place = gone.first().copied().filter(|at| *at < steps).unwrap_or(under);
        let blank = || Written { text: String::new(), by: None, empty: false };
        let is_blank = |line: Option<&Written>| line.is_none_or(|line| line.text.trim().is_empty());

        let (above, below) = self.lines.split_at(place);
        let mut after = above.to_vec();
        let is_new = !gone.contains(&place);
        if is_new && section.is_none() && !is_blank(after.last()) {
            after.push(blank());
        }
        let text: Vec<_> = text.trim().lines().map(str::trim).collect();
        let written = |(at, text): (usize, &&str)| Written { text: (*text).into(), by: Some((by, at)), empty: false };
        after.extend(text.iter().enumerate().map(written));
        for (at, line) in (place..).zip(below) {
            // Neither the old sentences nor a second empty line where they were.
            let is_double = is_blank(Some(line)) && is_blank(after.last()) && gone.contains(&at.saturating_sub(1));
            if gone.contains(&at) || is_double {
                continue;
            }
            if is_new && at == place && !is_blank(Some(line)) {
                after.push(blank());
            }
            after.push(line.clone());
        }

        let mut expected = said(&self.plan);
        let name = section.map(|at| self.plan.sections[at].name.clone()).unwrap_or_default();
        let text: Vec<_> = text.into_iter().map(plain).filter(|text| !text.is_empty()).collect();
        let nth = section.map_or(0, |at| self.plan.sections[..at].iter().filter(|it| it.name == name).count());
        match expected.1.iter_mut().filter(|it| it.0 == name).nth(nth) {
            Some(it) => it.1 = text.join("\n"),
            None => expected.1.insert(0, (name, text.join("\n"))),
        }
        let plan = read(&after);
        let none = 0..0;
        let fits = said(&plan) == expected && others(&plan, &after, &none) == others(&self.plan, &self.lines, &none);
        if fits {
            (self.lines, self.plan) = (after, plan);
        }
        fits
    }

    /// Puts a heading at the end, for a step that comes under it.
    pub(crate) fn add_section(&mut self, by: usize, name: &str) {
        let written = |text: String| Written { text, by: Some((by, 0)), empty: false };
        while self.lines.last().is_some_and(|line| line.text.trim().is_empty()) {
            self.lines.pop();
        }
        self.lines.extend(["".into(), format!("## {name}")].map(written));
        self.plan = read(&self.lines);
    }

    /// Takes a step out, and the heading over it if there's nothing else under that.
    pub(crate) fn take_out(&mut self, step: &Step) -> bool {
        let mut place = step.lines.clone();
        let only = |section: &&Section| {
            let has_name = !section.name.is_empty() && section.about.is_empty();
            has_name && !section.steps.is_empty() && section.steps.iter().all(|it| it.lines == place)
        };
        if let Some(heading) = self.plan.sections.iter().find(only).map(|section| section.lines.start) {
            if matches!(line(&self.lines[heading].text), Line::Heading(..)) {
                // Another change can still put a step there.
                self.lines[heading].empty = true;
            } else {
                // Words are only a heading while there's a list under them.
                place.start = heading;
            }
        }
        self.put(self.with_blank(place), Vec::new(), false)
    }

    /// Takes out the headings that no other change put a step under.
    pub(crate) fn tidy(&mut self) {
        let empty = self.plan.sections.iter().filter(|section| section.is_empty()).map(|section| section.lines.start);
        let empty: Vec<_> = empty.filter(|at| self.lines[*at].empty).collect();
        for at in empty.into_iter().rev() {
            self.lines.drain(self.with_blank(at..at + 1));
        }
        self.plan = read(&self.lines);
    }

    /// These lines, and the empty one after them if there's one before them too.
    fn with_blank(&self, lines: Range<usize>) -> Range<usize> {
        let is_blank = |at: usize| self.lines.get(at).is_some_and(|line| line.text.trim().is_empty());
        let both = is_blank(lines.end) && (lines.start == 0 || is_blank(lines.start - 1));
        lines.start..lines.end + usize::from(both)
    }

    /// Puts these lines there if they're read as one step, or as none, and every other step stays what it was.
    fn put(&mut self, place: Range<usize>, lines: Vec<Written>, is_step: bool) -> bool {
        let own = place.start..place.start + lines.len();
        let before = others(&self.plan, &self.lines, &place);
        let mut after = self.lines.clone();
        after.splice(place, lines);
        let plan = read(&after);
        let fits = plan.steps().any(|step| step.lines == own) == is_step && others(&plan, &after, &own) == before;
        if fits {
            (self.lines, self.plan) = (after, plan);
        }
        fits
    }
}
