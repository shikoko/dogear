//! Links from one page of the wiki to another: `[[windmill]]` and `[[windmill|the windmill]]`. src/lib/links.ts finds
//! the same ones, to show them.

use crate::wiki_form::fenced;

/// A page's name as links have it: small letters, with a dash for a space.
pub fn page_name(said: &str) -> String {
    said.trim().to_lowercase().split_whitespace().collect::<Vec<_>>().join("-")
}

/// The same, for a name that can also be written as a link.
pub(crate) fn page_said(said: &str) -> String {
    page_name(said.trim().trim_matches(['`', '[', ']']))
}

/// What's between double brackets in a line, without what's between backticks.
pub(crate) fn linked(raw: &str) -> Vec<&str> {
    let mut found = Vec::new();
    for words in raw.split('`').step_by(2) {
        let mut rest = words;
        while let Some((_, after)) = rest.split_once("[[") {
            let Some((link, after)) = after.split_once("]]") else { break };
            found.push(link);
            rest = after;
        }
    }
    found
}

/// The page that a link goes to.
pub(crate) fn goes_to(link: &str) -> String {
    page_name(link.split('|').next().unwrap_or_default())
}

/// The names of the pages that these lines link to, once each.
pub(crate) fn links_in(lines: &[&str]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (raw, is_code) in lines.iter().zip(fenced(lines)) {
        for name in linked(raw).into_iter().filter(|_| !is_code).map(goes_to) {
            if !name.is_empty() && !found.contains(&name) {
                found.push(name);
            }
        }
    }
    found
}

/// What's wrong with the links in a line.
pub(crate) fn mistakes(raw: &str) -> Vec<String> {
    let mut found = Vec::new();
    let words: Vec<_> = raw.split('`').step_by(2).collect();
    let count = |mark: &str| words.iter().map(|words| words.matches(mark).count()).sum::<usize>();
    if count("[[") != count("]]") {
        found.push("Close the link with two brackets, like `[[windmill]]` or `[[windmill|the windmill]]`.".into());
    }
    for link in linked(raw) {
        if let Some(words) = wrong_name(&goes_to(link)) {
            found.push(format!("\"[[{link}]]\" can't be a link. {words}"));
        }
    }
    found
}

/// The longest a page's name can be, as it's a file's name too.
const LONGEST: usize = 60;

/// Why no page can have this name.
pub(crate) fn wrong_name(name: &str) -> Option<String> {
    let is_plain = |letter: char| letter.is_alphanumeric() || letter == '-' || letter == '_';
    let is_reserved = crate::names::folder_name(name) != name;
    if name.is_empty() {
        Some("A page's name has to have something in it.".into())
    } else if name.chars().count() > LONGEST {
        Some(format!("A page's name has {LONGEST} letters at most."))
    } else if !name.chars().all(is_plain) || !name.contains(char::is_alphanumeric) || is_reserved {
        Some("A page's name has only letters, digits and dashes, like `old-mill`.".into())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_found_in_any_text() {
        let lines = [
            "[[ana|Ana]] pays twice. See [[Old Mill]] and [[ana]], not `[[code]]`",
            "```",
            "[[not this]]",
            "```",
            "- [[baking]]: and [[ |x]] and [[open",
        ];
        assert_eq!(links_in(&lines), ["ana", "old-mill", "baking"]);
    }

    #[test]
    fn a_link_that_cant_work_is_a_mistake() {
        assert!(mistakes("[[ana|Ana]] and [[Old Mill]] and `[[`").is_empty());
        assert!(mistakes("See [[ana").remove(0).starts_with("Close the link"));
        for link in ["[[a/b]]", "[[]]", "[[con]]", "[[what?|What]]"] {
            assert_eq!(mistakes(link).len(), 1, "{link}");
        }
        for name in ["windmill", "old-mill", "tom_2", "café"] {
            assert_eq!(wrong_name(name), None, "{name}");
        }
        for name in ["", "nul", "a.b", "..", "-", &"a".repeat(61)] {
            assert!(wrong_name(name).is_some(), "{name}");
        }
    }
}
