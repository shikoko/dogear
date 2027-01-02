//! How fast an app ran, in its own numbers. An app can say it in its live file (docs/telling-dogear.md), and a note keeps
//! that with everything else the app said.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// How many pictures it drew in a second.
pub(crate) const RATE: &str = "framesPerSecond";
/// What took how long, in milliseconds, with what each is called.
const PARTS: [(&str, &str); 4] = [("frameMs", "frame"), ("gameMs", "game"), ("drawMs", "draw"), ("gpuMs", "GPU")];
const LONGEST: &str = "longestFrameMs";
/// False if another window had the keyboard while it was measured. Unreal's editor draws only a few pictures a second then.
pub(crate) const IN_FRONT: &str = "inFront";

/// The numbers under the names they have in the live file, without what isn't one.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Performance(Map<String, Value>);

impl Performance {
    /// What's about this in all that an app said.
    pub fn of(said: &Map<String, Value>) -> Self {
        let names = [RATE, LONGEST].into_iter().chain(PARTS.map(|(name, _)| name));
        let is_number = |value: &&Value| value.as_f64().is_some_and(|number| number > 0.0);
        let number = |name: &str| Some((name.to_string(), said.get(name).filter(is_number)?.clone()));
        let mut its: Map<_, _> = names.filter_map(number).collect();
        if let Some(front) = said.get(IN_FRONT).filter(|front| front.is_boolean() && !its.is_empty()) {
            its.insert(IN_FRONT.into(), front.clone());
        }
        Self(its)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn number(&self, name: &str) -> Option<f64> {
        self.0.get(name).and_then(Value::as_f64)
    }

    pub(crate) fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    /// Dogear saw that another window had the keyboard. The app knows better, if it says so itself.
    pub fn was_behind(said: &mut Map<String, Value>) {
        if !Self::of(said).is_empty() {
            said.entry(IN_FRONT).or_insert(Value::Bool(false));
        }
    }

    /// The app got the keyboard only a moment ago. Its longest frame can be from before that, if it doesn't say so itself.
    pub fn came_to_front(said: &mut Map<String, Value>) {
        if !said.contains_key(IN_FRONT) {
            said.remove(LONGEST);
        }
    }

    /// The app says that its numbers aren't from when it had the keyboard.
    pub fn is_behind(said: &Map<String, Value>) -> bool {
        said.get(IN_FRONT) == Some(&Value::Bool(false))
    }

    /// In a line, for an AI. Empty if there are no numbers.
    pub fn in_words(&self) -> String {
        let number = |name: &str| self.number(name).map(short);
        let rate = number(RATE).map(|rate| format!("{rate} frames a second"));
        let parts = PARTS.into_iter().filter_map(|(name, what)| Some(format!("{what} {} ms", number(name)?)));
        let longest = number(LONGEST).map(|longest| format!("longest frame of the last 10 seconds {longest} ms"));
        let mut words = rate.into_iter().chain(parts).chain(longest).collect::<Vec<_>>().join(", ");
        if Self::is_behind(&self.0) && !words.is_empty() {
            words += ". Don't trust these numbers: another window had the keyboard, and an app can slow down then";
        }
        words
    }
}

/// With one digit after the point, if it has any.
pub(crate) fn short(number: f64) -> String {
    let short = format!("{number:.1}");
    short.strip_suffix(".0").map_or(short.clone(), str::to_string)
}

#[cfg(test)]
#[path = "performance_tests.rs"]
mod tests;
