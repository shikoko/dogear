//! The same note, answers or film, changed here and on another PC at once. `before` is how both had it. What only one side
//! changed is taken from that side. Where both changed the same thing it's as it is there, unless something would get lost.

use std::collections::BTreeSet;

use chrono::{DateTime, FixedOffset};
use serde_json::{Map, Value, json};

use crate::error::Result;

type Fields = Map<String, Value>;

/// What says where a note is on its way to being fixed. When it's sent back, all of these change together.
const STATE: [&str; 11] = [
    "status",
    "fix",
    "fixBranch",
    "fixSteps",
    "fixVersion",
    "fixPicture",
    "fixVideo",
    "fixIsPreview",
    "whyNoAfter",
    "fixedAt",
    "stillWrong",
];
/// Where someone is in a plan. It says nothing about the app.
const THE_PLACE: [&str; 3] = ["on", "went", "begun"];

pub(super) fn read(text: &str) -> Result<Fields> {
    Ok(serde_json::from_str(text.trim_start_matches('\u{feff}'))?)
}

fn written(fields: &Fields) -> Result<String> {
    Ok(serde_json::to_string_pretty(fields)?)
}

/// `now` and `me` are for what's written down about it.
pub(super) fn notes(before: &str, here: &str, there: &str, now: &str, me: u32) -> Result<String> {
    let (before, here, there) = (read(before)?, read(here)?, read(there)?);
    let mut note = fields(&before, &here, &there);
    if both_changed(&before, &here, &there, "status") {
        let first = if weight(&here, &before) > weight(&there, &before) { &here } else { &there };
        let names: &[&str] = if weight(first, &before).0 { &STATE } else { &["status", "fixedAt"] };
        take(&mut note, first, names);
    }
    if both_changed(&before, &here, &there, "marks") {
        take(&mut note, &there, &["marks", "markedPicture"]);
    }
    if both_changed(&before, &here, &there, "text") {
        // Nothing that was typed goes.
        let added = json!({ "text": here.get("text"), "at": now, "tries": count(&note, "stillWrong"), "by": me });
        if let Some(all) = note.entry("added").or_insert_with(|| json!([])).as_array_mut() {
            all.push(added);
        }
    }
    written(&note)
}

/// Sent back counts more than fixed: someone saw it go wrong. Then it's whatever is further on its way.
fn weight(note: &Fields, before: &Fields) -> (bool, usize) {
    let status = note.get("status").and_then(Value::as_str).unwrap_or_default();
    let sent_back = status == "claude" && count(note, "stillWrong") > count(before, "stillWrong");
    (sent_back, ["new", "claude", "check", "fixed"].iter().position(|it| *it == status).unwrap_or_default())
}

pub(super) fn answers(before: &str, here: &str, there: &str) -> Result<String> {
    let (before, here, there) = (read(before)?, read(here)?, read(there)?);
    let mut answers = fields(&before, &here, &there);
    let went = |of: &Fields| of.get("went").and_then(|it| DateTime::parse_from_rfc3339(it.as_str()?).ok());
    take(&mut answers, if went(&here) > went(&there) { &here } else { &there }, &THE_PLACE);
    let sides = [&before, &here, &there];
    if let Some(all) = answers.get_mut("steps") {
        for (key, here, there) in said_twice(sides.map(|it| it.get("steps"))) {
            all[key] = with_before(there, here);
        }
    }
    // In a plan for everyone, only one of the two is about what this person says now.
    if let Some(each) = answers.get_mut("each").and_then(Value::as_object_mut) {
        for (person, own) in each {
            for (key, here, there) in said_twice(sides.map(|it| it.get("each")?.get(person)?.get("steps"))) {
                own["steps"][key] = if at(here, "at") > at(there, "at") { here } else { there }.clone();
            }
        }
    }
    written(&answers)
}

/// The steps that both sides answered since, and not in the same way.
fn said_twice(steps: [Option<&Value>; 3]) -> impl Iterator<Item = (&str, &Value, &Value)> {
    let [before, here, there] = steps.map(|it| it.and_then(Value::as_object));
    let said = |it: &Value| (it["verdict"].clone(), it["text"].as_str().unwrap_or_default().to_string());
    here.zip(there).into_iter().flat_map(move |(here, there)| {
        there.iter().filter_map(move |(key, there)| {
            let (here, before) = (here.get(key)?, before.and_then(|it| it.get(key)));
            let both = Some(here) != before && Some(there) != before && said(here) != said(there);
            both.then_some((key.as_str(), here, there))
        })
    })
}

fn at(of: &Value, name: &str) -> Option<DateTime<FixedOffset>> {
    DateTime::parse_from_rfc3339(of.get(name)?.as_str()?).ok()
}

/// The answer that was there first, with the other one as something that was said before.
fn with_before(first: &Value, other: &Value) -> Value {
    let (mut first, mut other) = (first.clone(), other.clone());
    let said = |of: &mut Value| of.as_object_mut().and_then(|of| of.remove("before"));
    let [mut all, others] = [&mut first, &mut other].map(|of| match said(of) {
        Some(Value::Array(before)) => before,
        _ => Vec::new(),
    });
    let new: Vec<_> = others.into_iter().chain([other]).filter(|it| !all.contains(it)).collect();
    all.extend(new);
    first["before"] = Value::Array(all);
    first
}

/// The other one's newest version stays, if both have one. Whoever calls this keeps the one from here as another film.
pub(super) fn films(before: &str, here: &str, there: &str) -> Result<String> {
    let (before, mut here, there) = (read(before)?, read(here)?, read(there)?);
    let had = count(&before, "versions");
    if count(&there, "versions") > had
        && let Some(versions) = here.get_mut("versions").and_then(Value::as_array_mut)
    {
        versions.truncate(had);
    }
    written(&fields(&before, &here, &there))
}

/// Nothing is different but which step someone looks at.
pub fn is_only_the_place(before: &str, here: &str) -> bool {
    let [before, here] = [before, here].map(|text| {
        let mut answers = read(text).unwrap_or_default();
        THE_PLACE.iter().for_each(|name| drop(answers.remove(*name)));
        // In a plan for everyone, each has a place.
        if let Some(each) = answers.get_mut("each").and_then(Value::as_object_mut) {
            each.retain(|_, own| own.get("steps").and_then(Value::as_object).is_some_and(|steps| !steps.is_empty()));
            for own in each.values_mut().filter_map(Value::as_object_mut) {
                THE_PLACE.iter().for_each(|name| drop(own.remove(*name)));
            }
        }
        // Someone who only looks at a plan has a file without answers.
        answers.retain(|_, it| !it.as_object().is_some_and(Map::is_empty));
        answers
    });
    before == here
}

fn count(of: &Fields, name: &str) -> usize {
    of.get(name).and_then(Value::as_array).map_or(0, Vec::len)
}

fn take(to: &mut Fields, from: &Fields, names: &[&str]) {
    for name in names {
        match from.get(*name) {
            Some(value) => drop(to.insert((*name).into(), value.clone())),
            None => drop(to.remove(*name)),
        }
    }
}

/// And not to the same.
fn both_changed(before: &Fields, here: &Fields, there: &Fields, name: &str) -> bool {
    let (before, here, there) = (before.get(name), here.get(name), there.get(name));
    here != there && here != before && there != before
}

fn fields(before: &Fields, here: &Fields, there: &Fields) -> Fields {
    let names: BTreeSet<_> = there.keys().chain(here.keys()).collect();
    let either = |name: &&String| value(before.get(*name), here.get(*name), there.get(*name));
    names.iter().filter_map(|name| Some(((*name).clone(), either(name)?))).collect()
}

fn value(before: Option<&Value>, here: Option<&Value>, there: Option<&Value>) -> Option<Value> {
    if here == before || here == there {
        return there.cloned();
    }
    if there == before {
        return here.cloned();
    }
    match (here, there) {
        (Some(Value::Object(here)), Some(Value::Object(there))) => {
            let none = Map::new();
            let before = before.and_then(Value::as_object).unwrap_or(&none);
            Some(Value::Object(fields(before, here, there)))
        }
        (Some(Value::Array(here)), Some(Value::Array(there))) => {
            Some(Value::Array(list(before.and_then(Value::as_array).map_or(&[], Vec::as_slice), here, there)))
        }
        // One side took it out, and the other wrote something else.
        (here, there) => there.or(here).cloned(),
    }
}

/// Lists only get longer: what someone added, or a fix that didn't do it. The other side's come first.
fn list(before: &[Value], here: &[Value], there: &[Value]) -> Vec<Value> {
    let had = before.len();
    if here.len() < had || there.len() < had {
        return there.to_vec();
    }
    let in_both = before.iter().zip(here).zip(there);
    let mut all: Vec<_> =
        in_both.filter_map(|((before, here), there)| value(Some(before), Some(here), Some(there))).collect();
    all.extend_from_slice(&there[had..]);
    let new: Vec<_> = here[had..].iter().filter(|it| !there[had..].contains(it)).cloned().collect();
    all.extend(new);
    all
}

#[cfg(test)]
#[path = "merge_tests.rs"]
mod tests;
