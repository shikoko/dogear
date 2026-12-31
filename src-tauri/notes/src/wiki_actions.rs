//! The buttons of a wiki page, under "Quick actions": each has a name, and lines as a test plan's step has them. One press
//! does them all in order. Only the person can press one.

use std::ops::Range;

use serde::Serialize;

use crate::plan::{Line, line, plain};
use crate::plan_parts::{What, part};
use crate::plan_step::{commands_in, own_id};
use crate::plan_there::{goes, place_in};
use crate::run_line::hidden;

/// Each has a key, from 1 to 9.
const MOST: usize = 9;
/// It has to fit on a button.
const LONGEST: usize = 60;
const LONGEST_QUESTION: usize = 200;
const SURE: &str = "sure:";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Action {
    pub name: String,
    /// What to ask first, and it only goes on after a yes. Empty if it just does it.
    pub sure: String,
    pub does: Vec<Does>,
}

/// One thing that the app is asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Does {
    pub command: String,
    /// It takes them somewhere, so the command is never shown.
    pub goes: bool,
}

/// A line under "Quick actions".
enum Said<'a> {
    Name(&'a str),
    Sure(&'a str),
    Part(What, &'a str),
    Other,
}

fn said(raw: &str) -> Said<'_> {
    let read = line(raw);
    let (Line::Heading(_, words) | Line::Bullet(words) | Line::Numbered(words) | Line::Words(words)) = read;
    let bare = words.trim_start_matches('*');
    if bare.get(..SURE.len()).is_some_and(|start| start.eq_ignore_ascii_case(SURE)) {
        return Said::Sure(bare[SURE.len()..].trim_start_matches('*').trim());
    }
    match (part(words), read) {
        (Some((what, said)), _) => Said::Part(what, said),
        (None, Line::Bullet(_) | Line::Numbered(_)) => Said::Name(words),
        _ => Said::Other,
    }
}

/// What a `There:` or `Do:` line asks the app for.
fn does(what: What, said: &str) -> Vec<Does> {
    match what {
        What::There => place_in(said).map(|command| Does { command, goes: true }).into_iter().collect(),
        What::Do => commands_in(said).1.into_iter().map(|command| Does { goes: goes(&command), command }).collect(),
        _ => Vec::new(),
    }
}

pub(crate) fn actions_in(lines: &[&str], which: Range<usize>) -> Vec<Action> {
    let mut found: Vec<Action> = Vec::new();
    for raw in lines[which].iter().filter(|raw| !raw.trim().is_empty()) {
        match said(raw) {
            Said::Name(words) => found.push(Action { name: plain(&own_id(words).0), ..Action::default() }),
            Said::Sure(words) => {
                if let Some(action) = found.last_mut() {
                    action.sure = plain(words);
                }
            }
            Said::Part(what, words) => {
                if let Some(action) = found.last_mut() {
                    action.does.extend(does(what, words));
                }
            }
            Said::Other => {}
        }
    }
    found.retain(|action| !action.name.is_empty() && !action.does.is_empty());
    found
}

/// What's wrong under "Quick actions", each with its line, from 0.
pub(crate) fn mistakes(lines: &[&str], which: Range<usize>) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    // The line of the name before, and whether something is done under it.
    let mut last: Option<(usize, bool)> = None;
    let mut count = 0;
    let nothing = |last: Option<(usize, bool)>| {
        let (at, _) = last.filter(|(_, does)| !does)?;
        let words =
            "This button does nothing. Put a `There:` line under it, or a command between backticks after `Do:`.";
        Some((at, words.to_string()))
    };
    for at in which.filter(|at| !lines[*at].trim().is_empty()) {
        let mut add = |words: String| found.push((at, words));
        match said(lines[at]) {
            Said::Name(words) => {
                let name = plain(&own_id(words).0);
                if name.is_empty() {
                    add("Write what the button does after the dash, in a few words.".into());
                } else if name.chars().count() > LONGEST {
                    add(format!("Say what the button does in {LONGEST} letters or fewer."));
                }
                if name.contains('`') {
                    add("A button's name has no command in it. Put that on a `Do:` line under it.".into());
                }
                count += 1;
                if count == MOST + 1 {
                    add(format!("{MOST} buttons is the most, as each has a key. Leave out what's done least."));
                }
                found.extend(nothing(last));
                last = Some((at, name.is_empty()));
            }
            Said::Other => add(
                "Under \"Quick actions\", start a button with \"- \" and its name. Under that come its `There:`, `Do:` and \
                 `Sure:` lines."
                    .into(),
            ),
            _ if last.is_none() => add("Put the button's name above this, on a line that starts with \"- \".".into()),
            Said::Sure(words) if !words.ends_with('?') => {
                add("Write a question that Yes or No answers after \"Sure:\", and end it with a question mark.".into());
            }
            Said::Sure(words) if words.chars().count() > LONGEST_QUESTION => {
                add(format!("Ask it in {LONGEST_QUESTION} letters or fewer."));
            }
            Said::Sure(_) => {}
            Said::Part(what, words) => {
                let all = does(what, words);
                last = last.map(|(line, before)| (line, before || !all.is_empty() || !matches!(what, What::There | What::Do)));
                found.extend(in_part(what, words, &all).map(|words| (at, words)));
            }
        }
    }
    found.extend(nothing(last));
    found
}

fn in_part(what: What, said: &str, all: &[Does]) -> Option<String> {
    let odd = all.iter().find_map(|it| hidden(&it.command));
    if let Some(odd) = odd {
        return Some(format!(
            "The command has a character that can't be seen (U+{:04X}). Take it out.",
            u32::from(odd)
        ));
    }
    match what {
        What::There if all.is_empty() => Some(
            "Write only the command that takes them there after \"There:\", like `go 120 40 8` or `go baker`.".into(),
        ),
        What::Do if !said.matches('`').count().is_multiple_of(2) => {
            Some("A backtick is missing, so there's no telling where the command ends.".into())
        }
        What::Do if all.is_empty() => {
            Some("Put the command for the app between backticks after \"Do:\", like Do: `weather rain`.".into())
        }
        What::Do => all.iter().find(|it| it.goes).map(|it| {
            format!("The person never sees where a command goes. Write it on a line of its own: `There: {}`.", it.command)
        }),
        What::There => None,
        What::Run => Some(
            "A button only runs the app's own commands, and none in a terminal. Write one between backticks after \"Do:\"."
                .into(),
        ),
        _ => Some("A button has only `There:`, `Do:` and `Sure:` lines.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Vec<Action> {
        let lines: Vec<_> = text.lines().collect();
        actions_in(&lines, 0..lines.len())
    }

    fn wrong(text: &str) -> Vec<(usize, String)> {
        let lines: Vec<_> = text.lines().collect();
        mistakes(&lines, 0..lines.len())
    }

    #[test]
    fn a_button_does_its_lines_in_order() {
        let text = "- Skip to a night's grinding [id: night]\nThere: `go windmill`\nDo: `windmill built`\n  Do: `grain 2`, `night`\n\
                    - Start it over\nSure: What you've built will be gone. Start over?\nDo: `windmill reset`";
        assert!(wrong(text).is_empty(), "{:?}", wrong(text));
        let [skip, over] = read(text).try_into().unwrap();
        let does: Vec<_> = skip.does.iter().map(|it| (it.command.as_str(), it.goes)).collect();
        assert_eq!(does, [("go windmill", true), ("windmill built", false), ("grain 2", false), ("night", false)]);
        assert_eq!((skip.name.as_str(), skip.sure.as_str()), ("Skip to a night's grinding", ""));
        assert_eq!((over.sure.as_str(), over.does.len()), ("What you've built will be gone. Start over?", 1));
    }

    #[test]
    fn what_cant_be_a_button_says_why() {
        for (text, line, words) in [
            ("- Go to it", 0, "does nothing"),
            ("- Go to it\nThere: the old well", 0, "does nothing"),
            ("- Build\nRun: npm run build", 1, "none in a terminal"),
            ("- Rain\nDo: Make it rain", 1, "between backticks"),
            ("- Rain\nDo: `weather rain", 1, "backtick is missing"),
            ("- Rain\nDo: `go baker`", 1, "on a line of its own"),
            ("- Rain\nDo: `rain`\nSee: It rains", 2, "only `There:`"),
            ("- Rain\nSure: It will rain\nDo: `rain`", 1, "question mark"),
            ("Do: `rain`", 0, "name above"),
            ("Try these\n- Rain\nDo: `rain`", 0, "start a button"),
            ("- Rain\nDo: `ra\u{200b}in`", 1, "U+200B"),
        ] {
            let found = wrong(text);
            assert!(found.iter().any(|(at, it)| *at == line && it.contains(words)), "{text}: {found:?}");
        }
        let many = "- Rain\nDo: `rain`\n".repeat(11);
        assert_eq!(wrong(&many).len(), 1);
    }
}
