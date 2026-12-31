//! Changes single things in a wiki page, and leaves its other lines as they are. All the changes of a call go in, or none do.

use std::ops::Range;

use rmcp::schemars;
use serde::{Deserialize, Serialize};

use crate::wiki_form::{Page, Top, lines_of, read};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars", inline)]
pub enum Action {
    Replace,
    Add,
    Remove,
}

/// One section, by the words of its heading.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars", inline)]
pub struct ChangeSection {
    pub action: Action,
    /// The words of its heading, like "How it goes", without the `##`.
    pub heading: String,
    /// To replace or add: everything that goes under the heading, without the heading itself.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// To add: the heading of the section that it comes before. Leave it out to add it at the end.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub before: String,
}

/// What's different. What isn't given stays as it is. An empty text takes that line out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
#[schemars(crate = "rmcp::schemars", inline)]
pub struct PageChange {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The app's version that the page is about now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Where it is in the app, with commas between several places.
    #[serde(rename = "where", skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// What's different in the app, in a few words for the person. In other words than the page has now, it marks the page as
    /// changed for them, with these words at its top. Leave it out when you only mend something, like a typo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed: Option<String>,
    /// All the pictures that the page has from now on, in order, as on its `Picture:` lines: the name, a colon and what it
    /// shows, like "windmill.jpg: Built, with its sails up". An empty list takes them all out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pictures: Option<Vec<String>>,
    /// All of the new text between the lines about the page and its first heading.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Whole sections to replace, add or remove.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<ChangeSection>,
}

impl PageChange {
    /// It says nothing.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The page's text with these changes in it, or everything that's wrong with them.
    pub fn made_in(&self, text: &str) -> Result<String, Vec<String>> {
        let mut wrong = Vec::new();
        let mut lines: Vec<String> = lines_of(text).into_iter().map(str::to_string).collect();
        if let Some(title) = &self.title {
            let at = lines.iter().position(|raw| !raw.trim().is_empty()).unwrap_or_default();
            let place = if read(text).title.is_empty() { at..at } else { at..at + 1 };
            lines.splice(place, [format!("# {}", one_line(title))]);
        }
        let single = [
            (Top::Kind, &self.kind),
            (Top::Version, &self.version),
            (Top::Where, &self.place),
            (Top::Changed, &self.changed),
        ];
        for (top, value) in single {
            if let Some(value) = value {
                put_top(&mut lines, top, std::slice::from_ref(value));
            }
        }
        if let Some(pictures) = &self.pictures {
            put_top(&mut lines, Top::Picture, pictures);
        }
        if let Some(words) = &self.text {
            put_words(&mut lines, words);
        }
        for change in &self.sections {
            if let Err(words) = put_section(&mut lines, change) {
                wrong.push(words);
            }
        }
        if wrong.is_empty() { Ok(lines.join("\n") + "\n") } else { Err(wrong) }
    }
}

fn one_line(words: &str) -> String {
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn page_in(lines: &[String]) -> Page {
    read(&lines.join("\n"))
}

/// Puts these lines where the ones like them are, or where they belong among the others.
fn put_top(lines: &mut Vec<String>, top: Top, values: &[String]) {
    let page = page_in(lines);
    let old = page.top.get(&top).cloned().unwrap_or_default();
    let before = Top::ALL.iter().take_while(|it| **it != top).filter_map(|it| page.top.get(it)?.last()).max();
    let place = old.first().copied().or(before.map(|at| at + 1)).unwrap_or(usize::from(!page.title.is_empty()));
    for at in old.into_iter().rev() {
        lines.remove(at);
    }
    let new = values.iter().map(|value| one_line(value)).filter(|value| !value.is_empty());
    lines.splice(place..place, new.map(|value| format!("{} {value}", top.name())));
}

/// Text with one empty line before it, and one after it if something follows.
fn put(lines: &mut Vec<String>, mut place: Range<usize>, new: Vec<String>) {
    let is_blank = |lines: &[String], at: usize| lines.get(at).is_none_or(|raw| raw.trim().is_empty());
    while place.start > 0 && is_blank(lines, place.start - 1) {
        place.start -= 1;
    }
    while place.end < lines.len() && is_blank(lines, place.end) {
        place.end += 1;
    }
    let (is_first, is_last) = (place.start == 0, place.end >= lines.len());
    let mut all = Vec::new();
    if !new.is_empty() {
        all.extend((!is_first).then(String::new));
        all.extend(new);
    }
    all.extend((!is_last).then(String::new));
    lines.splice(place.start..place.end.min(lines.len()), all);
}

fn own_lines(text: &str) -> Vec<String> {
    text.trim_matches(['\n', '\r']).trim_end().lines().map(|raw| raw.trim_end().to_string()).collect()
}

fn put_words(lines: &mut Vec<String>, words: &str) {
    let place = page_in(lines).about_lines;
    put(lines, place, own_lines(words));
}

fn put_section(lines: &mut Vec<String>, change: &ChangeSection) -> Result<(), String> {
    let page = page_in(lines);
    let bare = |heading: &str| one_line(heading.trim().trim_start_matches('#')).trim_end_matches(':').to_lowercase();
    let find =
        |heading: &str| page.sections.iter().find(|it| bare(&it.name) == bare(heading)).map(|it| it.lines.clone());
    let headings: Vec<_> = page.sections.iter().map(|it| format!("\"{}\"", it.name)).collect();
    let there = if headings.is_empty() { "none".into() } else { headings.join(", ") };
    let missing = |heading: &str| format!("There's no heading \"{heading}\" on this page. Its headings: {there}.");
    let name = one_line(change.heading.trim().trim_start_matches('#'));
    if name.is_empty() {
        return Err("Say in `heading` which section it is.".into());
    }
    let mut text = own_lines(&change.text);
    // It may have come with its heading.
    if text.first().is_some_and(|raw| raw.starts_with("## ") && bare(raw) == bare(&name)) {
        text.remove(0);
    }
    if let Some(raw) = text.iter().find(|raw| raw.starts_with("# ") || raw.starts_with("## ")) {
        return Err(format!("\"{raw}\" would start another section. Give each section a change of its own."));
    }
    let is_there = find(&name);
    let place = match (change.action, is_there) {
        (Action::Add, Some(_)) => return Err(format!("There's a \"{name}\" already. To change it, `replace` it.")),
        (Action::Add, None) if change.before.trim().is_empty() => lines.len()..lines.len(),
        (Action::Add, None) => {
            let next = find(&change.before).ok_or_else(|| missing(&change.before))?;
            next.start..next.start
        }
        (_, None) => return Err(missing(&name)),
        (Action::Remove, Some(at)) => {
            put(lines, at, Vec::new());
            return Ok(());
        }
        (Action::Replace, Some(at)) => at,
    };
    // Its heading stays as it was written.
    let heading = if place.is_empty() { format!("## {name}") } else { lines[place.start].clone() };
    text.insert(0, heading);
    put(lines, place, text);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "# The windmill\nPage: windmill\nKind: Things to build\nChanged: Ana buys flour\nPicture: a.jpg: Built\n\n\
                        You grind grain in it.\n\n## How it goes\n- Find the planks\n\n## Leads to\n- [[baking]]\n";

    fn changed(change: &str) -> String {
        serde_json::from_str::<PageChange>(change).unwrap().made_in(PAGE).unwrap()
    }

    #[test]
    fn single_lines_change_and_the_rest_stays() {
        let text =
            changed(r#"{ "title": "The old\n windmill", "version": "0.5", "where": "Old Street", "changed": "" }"#);
        assert_eq!(
            text,
            PAGE.replace("# The windmill", "# The old windmill")
                .replace("Changed: Ana buys flour\n", "Version: 0.5\nWhere: Old Street\n")
        );
        let text = changed(r#"{ "pictures": ["b.png: At night", "c.png"], "text": "It's on the hill." }"#);
        assert_eq!(
            text,
            PAGE.replace("Picture: a.jpg: Built", "Picture: b.png: At night\nPicture: c.png")
                .replace("You grind grain in it.", "It's on the hill.")
        );
        assert_eq!(
            changed(r#"{ "pictures": [], "text": "" }"#),
            PAGE.replace("Picture: a.jpg: Built\n\nYou grind grain in it.\n", "")
        );
    }

    #[test]
    fn a_section_is_replaced_added_or_taken_out() {
        let text = changed(
            r###"{ "sections": [
                { "action": "replace", "heading": "how it goes", "text": "## How it goes\n- Find the well\n" },
                { "action": "add", "heading": "Good to know", "text": "It rains.", "before": "Leads to" },
                { "action": "remove", "heading": "Leads to" },
                { "action": "add", "heading": "Leads to", "text": "- [[ana]]" }
            ] }"###,
        );
        let (before, _) = PAGE.split_once("- Find").unwrap();
        assert_eq!(text, format!("{before}- Find the well\n\n## Good to know\nIt rains.\n\n## Leads to\n- [[ana]]\n"));
    }

    #[test]
    fn what_cant_be_changed_says_why() {
        for (change, words) in [
            (
                r#"{ "action": "replace", "heading": "What it gives", "text": "Fish" }"#,
                "Its headings: \"How it goes\", \"Leads to\".",
            ),
            (r#"{ "action": "add", "heading": "Leads to", "text": "Fish" }"#, "`replace` it"),
            (r#"{ "action": "add", "heading": "New", "text": "Fish", "before": "Old" }"#, "no heading \"Old\""),
            (r###"{ "action": "add", "heading": "New", "text": "Fish\n## More\nFish" }"###, "another section"),
            (r#"{ "action": "remove", "heading": " " }"#, "which section"),
        ] {
            let change = PageChange { sections: vec![serde_json::from_str(change).unwrap()], ..PageChange::default() };
            let wrong = change.made_in(PAGE).unwrap_err().join("\n");
            assert!(wrong.contains(words), "{wrong}");
        }
    }
}
