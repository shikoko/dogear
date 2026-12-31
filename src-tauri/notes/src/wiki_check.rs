//! Finds every mistake in a wiki page at once, for the AI that wrote it. A page with mistakes is still shown as well as it can
//! be (wiki_form.rs).

use crate::plan;
use crate::plan_buttons;
use crate::plan_check::{self, Mistake};
use crate::plan_there;
use crate::wiki_actions;
use crate::wiki_form::{Page, Section, Top, What, alone, fenced, lines_of, picture, read};
use crate::wiki_links::{self, page_name, wrong_name};

const LONGEST: usize = 60_000;
const LONGEST_TITLE: usize = 80;
/// It's a heading in the list of pages.
const LONGEST_KIND: usize = 40;
const LONGEST_WORDS: usize = 300;
const MOST_PICTURES: usize = 12;

/// Every mistake in this page, in the order of its lines.
pub(crate) fn mistakes(text: &str) -> Vec<Mistake> {
    let page = read(text);
    let lines = lines_of(text);
    let mut found = about_the_page(&page, &lines);
    let length = text.chars().count();
    if length > LONGEST {
        found.push(at(0, format!("The page is {length} letters long, and {LONGEST} is the most. Make several of it.")));
    }
    for (number, (raw, is_code)) in lines.iter().zip(fenced(&lines)).enumerate() {
        if !is_code {
            found.extend(wiki_links::mistakes(raw).into_iter().map(|words| at(number, words)));
        }
    }
    if fenced(&lines).last() == Some(&true) && !lines.last().is_some_and(|raw| raw.trim_start().starts_with("```")) {
        found.push(at(lines.len() - 1, "This block of code has no end. Close it with ```.".into()));
    }
    for section in &page.sections {
        found.extend(in_section(section, &lines));
    }
    found.sort_by_key(|mistake| mistake.line);
    found
}

fn at(line: usize, words: String) -> Mistake {
    Mistake { line: line + 1, words }
}

fn about_the_page(page: &Page, lines: &[&str]) -> Vec<Mistake> {
    let mut found = Vec::new();
    let mut add = |line: usize, words: String| found.push(at(line, words));
    if page.title.is_empty() {
        add(0, "Start with the page's title, like `# The windmill`.".into());
    } else if page.title.chars().count() > LONGEST_TITLE {
        add(0, format!("The title has {LONGEST_TITLE} letters at most."));
    }
    // Where a line that's missing would go: under the title.
    let under = lines.iter().position(|raw| raw.starts_with("# ")).map_or(0, |at| at + 1);
    let need = "with nothing between them but lines like it";
    if !page.top.contains_key(&Top::Page) {
        add(under, format!("Give the page its own name under the title, {need}, like `Page: windmill`."));
    }
    if !page.top.contains_key(&Top::Kind) {
        add(under, format!("Say what kind of page it is under the title, {need}, like `Kind: Things to build`."));
    }
    for (top, places) in &page.top {
        for place in places {
            let said = Top::said(lines[*place]).map_or("", |(_, said)| said);
            if let Some(words) = in_top(*top, said) {
                add(*place, words);
            }
        }
        if let Some(second) = places.get(1).filter(|_| *top != Top::Picture) {
            add(*second, format!("There's a second \"{}\" line. Only one can be there.", top.name()));
        }
    }
    if let Some(over) = page.top.get(&Top::Picture).and_then(|places| places.get(MOST_PICTURES)) {
        add(*over, format!("A page has {MOST_PICTURES} pictures at most."));
    }
    found
}

fn in_top(top: Top, said: &str) -> Option<String> {
    let name = top.name();
    let length = said.chars().count();
    if said.is_empty() {
        return Some(format!("There's nothing after \"{name}\"."));
    }
    match top {
        Top::Page => wrong_name(&page_name(&said.replace('`', ""))),
        Top::Kind if length > LONGEST_KIND => {
            Some(format!("A kind is a heading that several pages share, of {LONGEST_KIND} letters at most."))
        }
        Top::Version if said.contains(char::is_whitespace) => {
            Some(format!("Write only the app's version after \"{name}\", or leave the line out."))
        }
        Top::Where | Top::Changed if length > LONGEST_WORDS => {
            Some(format!("Say it in {LONGEST_WORDS} letters or fewer."))
        }
        Top::Picture if picture(said).file.is_empty() => Some(format!(
            "Write the picture's name after \"{name}\", then a colon and what it shows, like `{name} windmill.jpg: Built, \
             with its sails up`. It's a PNG, JPEG or WebP."
        )),
        Top::Picture if length > LONGEST_WORDS + 200 => Some("Say what the picture shows in a few words.".into()),
        _ => None,
    }
}

fn in_section(section: &Section, lines: &[&str]) -> Vec<Mistake> {
    let heading = section.lines.start;
    let under = heading + 1..section.lines.end;
    let is_empty = lines[under.clone()].iter().all(|raw| raw.trim().is_empty());
    let nothing = || vec![at(heading, format!("There's nothing under \"{}\".", section.name))];
    match section.what {
        // Then it's one of the dead ends, and the person can see which those are.
        What::Leads => Vec::new(),
        _ if section.name.is_empty() => vec![at(heading, "Write the heading's name after the marks.".into())],
        _ if is_empty => nothing(),
        What::Words => Vec::new(),
        What::Actions => {
            let found = wiki_actions::mistakes(lines, under);
            found.into_iter().map(|(line, words)| at(line, words)).collect()
        }
        What::Steps => {
            let text = alone(lines, &under);
            if section.steps.iter().all(|part| part.steps.is_empty()) {
                return vec![at(
                    heading + 1,
                    "Start each thing that happens with \"- \", as a test plan's step.".into(),
                )];
            }
            let mut found = plan_check::mistakes(&text);
            found.extend(plan_there::elsewhere(&text));
            found.extend(plan_buttons::mentions(&text, &plan::read(&text)));
            found
        }
    }
}

#[cfg(test)]
#[path = "wiki_check_tests.rs"]
mod tests;
