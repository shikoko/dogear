//! Finds every mistake in a test case at once, for the AI that wrote it. One with mistakes is still shown as well as it can be
//! (case_form.rs).

use std::collections::BTreeSet;

use crate::case_form::{Case, Top, is_run, pages_said, read};
use crate::plan::{self, Kind, Line, line};
use crate::plan_buttons;
use crate::plan_check::{self, Mistake};
use crate::plan_there;
use crate::wiki_form::{alone, fenced, lines_of};
use crate::wiki_links::{page_name, wrong_name};

const LONGEST: usize = 20_000;
const LONGEST_TITLE: usize = 80;
/// A label is a word or two, and stands in a row of them.
const LONGEST_LABEL: usize = 30;
const MOST_PAGES: usize = 6;
/// It's one thing that can work or not. More than this is several.
const MOST_STEPS: usize = 30;

fn at(line: usize, words: impl Into<String>) -> Mistake {
    Mistake { line: line + 1, words: words.into() }
}

/// Every mistake in this test case, in the order of its lines. `pages` are the names of the wiki's. Without any, there's no
/// wiki for it to belong to.
pub(crate) fn mistakes(text: &str, pages: &BTreeSet<String>) -> Vec<Mistake> {
    let case = read(text);
    let lines = lines_of(text);
    let mut found = about_it(&case, &lines, pages);
    let length = text.chars().count();
    if length > LONGEST {
        found.push(at(0, format!("The test case is {length} letters long, and {LONGEST} is the most.")));
    }
    for (number, (raw, is_code)) in lines.iter().zip(fenced(&lines)).enumerate().skip(case.head) {
        if !is_code && matches!(line(raw), Line::Heading(..)) {
            found.push(at(
                number,
                "A test case has no headings but its title. Make several of it, or leave this one out.",
            ));
        }
    }
    if case.steps.is_empty() {
        found.push(at(case.head, "There are no steps. Start each one with \"- \"."));
    } else if case.steps.len() > MOST_STEPS {
        let count = case.steps.len();
        found.push(at(case.head, format!("It has {count} steps, and {MOST_STEPS} is the most. Make several of it.")));
    }
    found.extend(in_steps(&case, &lines));
    if !case.steps.is_empty() {
        let body = alone(&lines, &case.body);
        let plan = plan::read(&body);
        for section in plan.sections.iter().filter(|section| !section.name.is_empty()) {
            if !matches!(line(lines[section.lines.start]), Line::Heading(..)) {
                found.push(at(section.lines.start, "End this sentence with a full stop, or it's read as a heading."));
            }
        }
        found.extend(plan_check::mistakes(&body));
        found.extend(plan_there::elsewhere(&body));
        found.extend(plan_buttons::mentions(&body, &plan));
    }
    found.sort_by_key(|mistake| mistake.line);
    found
}

fn about_it(case: &Case, lines: &[&str], pages: &BTreeSet<String>) -> Vec<Mistake> {
    let mut found = Vec::new();
    let mut add = |line: usize, words: String| found.push(at(line, words));
    if case.title.is_empty() {
        add(0, "Start with what it's called, like `# Buy a loaf from the baker`.".into());
    } else if case.title.chars().count() > LONGEST_TITLE {
        add(0, format!("The title has {LONGEST_TITLE} letters at most."));
    }
    // Where a line that's missing would go: under the title.
    let under = lines.iter().position(|raw| raw.starts_with("# ")).map_or(0, |at| at + 1);
    let need = "with nothing between them but lines like it";
    for (top, like) in [(Top::Case, "buy-a-loaf"), (Top::Type, "Quest"), (Top::Part, "Shops")] {
        if !case.top.contains_key(&top) {
            add(under, format!("Say its \"{0}\" under the title, {need}, like `{0} {like}`.", top.name()));
        }
    }
    if !pages.is_empty() && !case.top.contains_key(&Top::Page) {
        let words = "Say which page of the wiki says how this should work, like `Page: bakery`. Several have commas between \
                     them. `list_pages` gives their names, and `send_pages` writes one that isn't there yet.";
        add(under, words.into());
    }
    for (top, places) in &case.top {
        for place in places {
            let said = Top::said(lines[*place]).map_or("", |(_, said)| said);
            if let Some(words) = in_top(*top, said, pages) {
                add(*place, words);
            }
        }
        if let Some(second) = places.get(1) {
            add(*second, format!("There's a second \"{}\" line. Only one can be there.", top.name()));
        }
    }
    found
}

fn in_top(top: Top, said: &str, pages: &BTreeSet<String>) -> Option<String> {
    if said.is_empty() {
        return Some(format!("There's nothing after \"{}\". Write it, or leave the line out.", top.name()));
    }
    match top {
        Top::Case => wrong_name(&page_name(&said.replace('`', ""))).map(|words| words.replace("A page's", "Its")),
        Top::Type | Top::Part | Top::About if said.chars().count() > LONGEST_LABEL => {
            Some(format!("It's a word or two, of {LONGEST_LABEL} letters at most."))
        }
        Top::Page => wrong_pages(&pages_said(said), pages),
        _ => None,
    }
}

/// Why a test case can't belong to these pages.
pub(crate) fn wrong_pages(names: &[String], pages: &BTreeSet<String>) -> Option<String> {
    if names.len() > MOST_PAGES {
        return Some(format!("A test case belongs to {MOST_PAGES} pages at most."));
    }
    let missing: Vec<_> = names.iter().filter(|name| !pages.contains(*name)).map(|name| format!("`{name}`")).collect();
    (!missing.is_empty()).then(|| {
        format!(
            "The wiki has no page called {}. `list_pages` gives the names of the ones there are, and `send_pages` writes a \
             new one.",
            missing.join(" or ")
        )
    })
}

/// What a plan's step can have and a test case's can't, as it's done again and again.
fn in_steps(case: &Case, lines: &[&str]) -> Vec<Mistake> {
    let mut found = Vec::new();
    for step in &case.steps {
        let first = step.lines.start;
        let mut add = |words: &str| found.push(at(first, words));
        match step.kind {
            Kind::Stop => add("A test case has no stops. It's done again and again, also when nobody waits for it."),
            Kind::Ask => add("A test case has no questions. Say what the person should see."),
            Kind::Step => {}
        }
        if !step.note.is_empty() {
            add("A test case has no `[note: …]`, as notes get fixed and it stays. Say what the person should see.");
        }
        if !step.again.is_empty() {
            add("A test case has no `[again: …]`. Use `test_again` for the ones that have to be tested again.");
        }
        if step.git {
            add("A test case changes no git. Put that in a plan with `send_plan`.");
        }
        if is_run(lines[first]) {
            add("Start the step with what it's for, and put the `Run:` on a line of its own under it.");
        }
    }
    found.dedup();
    found
}

#[cfg(test)]
#[path = "case_check_tests.rs"]
mod tests;
