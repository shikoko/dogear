//! A step with a place has the button Go there right beside its words. So "Go to the baker: press T (Go there)" says it
//! twice. An agent is told to leave that out, and it's taken out of plans that have it already.

use std::ops::Range;

use crate::plan::{Line, Plan, Step, line, plain};
use crate::plan_check::Mistake;
use crate::plan_parts::{What, part};
use crate::plan_step::{linked, own_id, said_aside};

/// What the words before a button's name or its key are about.
const PRESS: [&str; 16] = [
    "press", "pressing", "click", "clicking", "tap", "tapping", "hit", "hitting", "push", "pushing", "use", "using",
    "choose", "choosing", "with", "via",
];
/// What can stand between them without saying anything else.
const BETWEEN: [&str; 11] = ["the", "on", "or", "key", "button", "in", "dogear", "dogear's", "small", "box", "either"];
const BEFORE: [&str; 5] = ["and", "then", "just", "by", "simply"];

/// Words at the end of a clause that are only about the button, as "press T" in "Go to the baker and press T".
struct Said {
    at: Range<usize>,
    /// The words are all there is in the clause.
    is_all: bool,
    has_key: bool,
    has_name: bool,
    /// "Go there" can also be something to do. It isn't between brackets, or after "press".
    is_button: bool,
}

/// Each word in small letters, without the marks around it.
fn words_in(words: &str, at: &Range<usize>) -> Vec<(Range<usize>, String)> {
    let mut found = Vec::new();
    let mut from = at.start;
    for word in words[at.clone()].split_inclusive(char::is_whitespace) {
        let bare = word.trim_matches(|letter: char| !letter.is_alphanumeric());
        if !bare.is_empty() {
            found.push((from..from + word.trim_end().len(), bare.replace('’', "'").to_lowercase()));
        }
        from += word.len();
    }
    found
}

/// What stands between commas, colons, brackets, dashes and full stops, and whether it's between brackets.
fn clauses(words: &str) -> Vec<(Range<usize>, bool)> {
    let (mut found, mut from, mut inside) = (Vec::new(), 0, false);
    for (at, mark) in words.char_indices() {
        let next = words[at + mark.len_utf8()..].chars().next();
        let ends = match mark {
            ':' | ',' | ';' | '(' | ')' | '[' | ']' | '–' | '—' => true,
            '.' | '-' => next.is_none_or(char::is_whitespace),
            _ => false,
        };
        if ends {
            found.push((from..at, inside));
            (from, inside) = (at + mark.len_utf8(), matches!(mark, '(' | '['));
        }
    }
    found.push((from..words.len(), inside));
    found.retain(|(at, _)| !words[at.clone()].trim().is_empty());
    found
}

fn said_in(words: &str, clause: &Range<usize>, inside: bool) -> Option<Said> {
    let each = words_in(words, clause);
    let (mut from, mut at) = (each.len(), each.len());
    let (mut has_key, mut has_name, mut has_press) = (false, false, false);
    while at > 0 {
        let word = each[at - 1].1.as_str();
        if word == "there" && at > 1 && each[at - 2].1 == "go" {
            has_name = true;
            at -= 2;
            from = at;
        } else if word == "t" || matches!(word.as_bytes(), [b'1'..=b'9']) {
            has_key |= word == "t";
            at -= 1;
            from = at;
        } else if PRESS.contains(&word) {
            has_press = true;
            at -= 1;
            from = at;
        } else if BETWEEN.contains(&word) {
            at -= 1;
        } else {
            break;
        }
    }
    while from > 0 && has_press && BEFORE.contains(&each[from - 1].1.as_str()) {
        from -= 1;
    }
    // "The Go there button" starts with what can stand between them.
    let is_all = from == 0 || at == 0;
    let has_button = each.iter().skip(from).any(|it| it.1 == "button");
    let is_button = has_press || has_button || (inside && is_all);
    let start = if is_all { clause.start } else { each.get(from)?.0.start };
    let counts = (has_key || has_name) && (is_all || has_press);
    counts.then_some(Said { at: start..clause.end, is_all, has_key, has_name, is_button })
}

/// Everything in the words that's only about the button. What stands in several clauses, as "press T (Go there)", is one.
fn all_said(words: &str) -> Vec<Said> {
    let mut found: Vec<Said> = Vec::new();
    let mut goes_on = false;
    for (clause, inside) in clauses(words) {
        let said = said_in(words, &clause, inside);
        let was = std::mem::replace(&mut goes_on, said.is_some());
        match (said, found.last_mut()) {
            (Some(said), Some(last)) if was && said.is_all => {
                last.at.end = said.at.end;
                last.is_button |= said.is_button || (last.has_name && said.has_key) || (last.has_key && said.has_name);
                last.has_key |= said.has_key;
                last.has_name |= said.has_name;
            }
            (Some(said), _) => found.push(said),
            (None, _) => {}
        }
    }
    found
}

/// The words without what's only about the button. None if there's nothing like that, or nothing before it.
fn without(words: &str) -> Option<String> {
    let said = all_said(words)
        .into_iter()
        .rev()
        .filter(|said| said.is_button && said.has_name && words[..said.at.start].contains(char::is_alphabetic));
    let mut rest = words.to_string();
    for Said { at, .. } in said {
        let before = rest[..at.start].trim_end_matches([' ', ':', ',', ';', '(', '[', '.', '-', '–', '—']);
        let taken = &rest[before.len()..at.end];
        let is_open = taken.contains(['(', '[']);
        let after = &rest[at.end..];
        let after = if is_open { after.strip_prefix([')', ']']).unwrap_or(after) } else { after };
        rest = format!("{before}{after}");
    }
    let rest = rest.trim();
    (rest != words.trim()).then(|| rest.to_string())
}

/// They're about nothing else.
fn is_only_that(words: &str) -> bool {
    let all = all_said(words);
    let is_rest = |at: usize| !words[at..].contains(char::is_alphanumeric);
    matches!(&all[..], [said] if said.is_button && said.has_name && said.at.start == 0 && is_rest(said.at.end))
}

/// The button is named anywhere in the words, as in "Press Go there to visit the baker".
fn names_it(words: &str) -> bool {
    let in_clause = |(clause, _): &(Range<usize>, bool)| {
        let each: Vec<_> = words_in(words, clause).into_iter().map(|it| it.1).collect();
        let mut pairs = each.windows(2).enumerate().filter(|(_, two)| two[0] == "go" && two[1] == "there");
        pairs.any(|(at, _)| {
            let is_between = |word: &&String| BETWEEN.contains(&word.as_str()) || matches!(word.as_str(), "t" | "to");
            let before = each[..at].iter().rev().find(|word| !is_between(word));
            let is_key = each[..at].ends_with(&["t".to_string(), "to".to_string()]);
            let is_pressed = !each[..at].ends_with(&["to".to_string()]) || is_key;
            each.get(at + 2).is_some_and(|word| word == "button")
                || (is_pressed && before.is_some_and(|word| PRESS.contains(&word.as_str())))
        })
    };
    all_said(words).iter().any(|said| said.is_button && said.has_name) || clauses(words).iter().any(in_clause)
}

/// They end in Dogear's own key, and don't say what else it would do: "Go to the baker, press T".
fn ends_in_the_key(words: &str) -> bool {
    let last = all_said(words).pop().filter(|said| said.has_key && said.is_button);
    last.is_some_and(|said| !words[said.at.end..].contains(char::is_alphanumeric))
}

/// The button is there. A step that checks a note has it if the note has a place.
fn has_place(step: &Step) -> bool {
    step.parts.iter().any(|part| part.what == What::There)
}

/// Takes it out of the words you see. The steps have their keys already, so their answers stay.
pub(crate) fn tidy(plan: &mut Plan) {
    for step in plan.sections.iter_mut().flat_map(|section| &mut section.steps) {
        if !has_place(step) && step.note.is_empty() {
            continue;
        }
        let before_a_place: Vec<_> = (1..=step.parts.len())
            .map(|next| step.parts.get(next).is_some_and(|part| part.what == What::There))
            .collect();
        let mut next = before_a_place.into_iter();
        step.parts.retain(|part| {
            let is_beside = next.next().unwrap_or_default();
            !(is_beside && part.what == What::Do && part.commands.is_empty() && is_only_that(&part.text))
        });
        let parts = step.parts.iter_mut().filter(|part| part.what == What::Do).map(|part| &mut part.text);
        for words in [&mut step.text, &mut step.title].into_iter().chain(parts) {
            if let Some(rest) = without(words) {
                *words = rest;
            }
        }
    }
}

/// Where a plan says to press the button. One from before can say so, as with the places (plan_there.rs), so this isn't
/// one of the other mistakes either.
pub(crate) fn mentions(text: &str, plan: &Plan) -> Vec<Mistake> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found: Vec<Mistake> = Vec::new();
    for step in plan.steps() {
        let mut fenced = false;
        for at in step.lines.clone() {
            let Some(raw) = lines.get(at) else { continue };
            fenced ^= raw.trim_start().starts_with("```");
            let Some(words) = to_do(raw).filter(|_| !fenced) else { continue };
            let next = lines.get(at + 1).is_some_and(|raw| what(raw) == Some(What::There));
            let rest = without(&words);
            let is_named = if has_place(step) { names_it(&words) } else { !step.note.is_empty() && rest.is_some() };
            let words = if is_named {
                let only = rest.unwrap_or_else(|| "Go to the baker".into());
                format!(
                    "The button Go there is right beside these words, so don't say to press it, and don't name its key. Say \
                     only what to do, like \"{only}\"."
                )
            } else if next && ends_in_the_key(&words) {
                "The button Go there is right beside these words, and T is its key, so leave the key out. If T is a key in \
                 the app, say what it does there, like \"Press T to open the map\"."
                    .to_string()
            } else {
                continue;
            };
            let mistake = Mistake { line: at + 1, words };
            // A step that checks several notes is one for each.
            if !found.contains(&mistake) {
                found.push(mistake);
            }
        }
    }
    found
}

fn what(raw: &str) -> Option<What> {
    let (Line::Bullet(words) | Line::Words(words)) = line(raw) else { return None };
    part(words).map(|it| it.0)
}

/// What a line says to do, without what's in brackets for Dogear.
fn to_do(raw: &str) -> Option<String> {
    let (Line::Bullet(words) | Line::Numbered(words) | Line::Words(words)) = line(raw) else { return None };
    let words = match part(words) {
        Some((What::Do, said)) => said,
        Some(_) => return None,
        None => words,
    };
    Some(plain(&said_aside(&linked(&own_id(words).0).0, "again").0))
}

#[cfg(test)]
#[path = "plan_buttons_tests.rs"]
mod tests;
