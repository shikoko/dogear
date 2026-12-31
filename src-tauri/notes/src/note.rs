//! A note, as it's kept in its folder's `note.json`.

use chrono::{DateTime, Local, TimeDelta};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

use crate::films::Moment;
use crate::marks::Mark;
use crate::performance::Performance;

/// A picture or a video that isn't there by now won't come: Dogear was stopped, or the cloud copy is full.
const COMES_WITHIN: TimeDelta = TimeDelta::minutes(30);

/// Where a note is on its way to being fixed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Written down, and nobody's on it yet.
    #[default]
    New,
    /// Given to Claude.
    Claude,
    /// Claude says it's fixed: look at it yourself.
    Check,
    Fixed,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Note {
    /// What you said, in your words.
    pub text: String,
    /// Who made it, by their number in a shared project (who.rs).
    #[serde(skip_serializing_if = "nobody", deserialize_with = "person")]
    pub by: u32,
    /// The others who saw the same, so that they don't have to write it down again.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<Also>,
    /// What you added later, the oldest first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub added: Vec<Added>,
    /// You changed it after Claude got it, and Claude hasn't read that yet.
    #[serde(skip_serializing_if = "is_false", deserialize_with = "yes")]
    pub unread: bool,
    pub status: Status,
    /// What it's about: one of the kinds there are, and a part of the app (labels.rs). Empty until an AI has looked.
    #[serde(skip_serializing_if = "String::is_empty", deserialize_with = "text")]
    pub kind: String,
    #[serde(skip_serializing_if = "String::is_empty", deserialize_with = "text")]
    pub part: String,
    /// You chose them yourself.
    #[serde(skip_serializing_if = "is_false", deserialize_with = "yes")]
    pub your_labels: bool,
    /// What was changed to fix it, in Claude's words.
    pub fix: String,
    /// The git branch the fix is on.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub fix_branch: String,
    /// What to do before the fix shows, in order: "Pull", "Build".
    #[serde(skip_serializing_if = "Vec::is_empty", deserialize_with = "one_or_more")]
    pub fix_steps: Vec<String>,
    /// The app's first version with the fix, in the app's own words.
    #[serde(skip_serializing_if = "String::is_empty", deserialize_with = "text")]
    pub fix_version: String,
    /// Claude's picture of it fixed, from the running app: a file in the note's folder.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub fix_picture: String,
    /// The same, as a video.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub fix_video: String,
    /// They show the fix in a preview, not in the running app.
    #[serde(skip_serializing_if = "is_false", deserialize_with = "yes")]
    pub fix_is_preview: bool,
    /// Why there's no video of the fix, or no picture, in Claude's words.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub why_no_after: String,
    /// Claude was asked for a video of the fix. Dogear didn't always ask.
    #[serde(skip_serializing_if = "is_false")]
    pub asked_for_video: bool,
    /// When you marked it fixed, with the time zone.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub fixed_at: String,
    /// Where it went and when, the oldest first (moves.rs). Older notes don't have it all.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub moved: Vec<Moved>,
    /// The fixes that didn't do it, the oldest first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub still_wrong: Vec<Again>,
    /// The program's file name, like "tributary.exe".
    pub app: String,
    /// The window's title.
    pub window: String,
    /// When the shortcut was pressed, with the time zone.
    pub at: String,
    /// File names in the note's folder. Empty until they're made, or if they couldn't be.
    pub picture: String,
    /// What you drew on it, and the picture with that on it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<Mark>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub marked_picture: String,
    /// The picture again, small, for the list of notes: the full-size one can be very big.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub thumbnail: String,
    pub clip: String,
    pub frames: Vec<String>,
    /// How much of the clip comes before the shortcut, and how much after.
    pub clip_seconds: f64,
    pub clip_seconds_after: f64,
    /// What the app said about itself (told.rs): the branch it was on, the end of its log, and
    /// where you were in it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub branch: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub log: String,
    #[serde(skip_serializing_if = "Map::is_empty")]
    pub place: Map<String, Value>,
    /// The test plan you were on when you made it, by its file's name without the ending, and the step's key (plans.rs).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub plan: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub step: String,
    /// The page of the project's wiki that it belongs to, by its name (wiki.rs).
    #[serde(skip_serializing_if = "String::is_empty", deserialize_with = "text")]
    pub page: String,
    /// The moment of a preview film that it's about (films.rs). `picture` is that one of the film.
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "moment")]
    pub film: Option<Moment>,
    /// Why the picture or the clip is missing, if it is.
    pub problem: String,
    /// Dogear hasn't saved all of what belongs to it yet: the picture, and the clip if you wanted one.
    #[serde(skip_serializing_if = "is_false", deserialize_with = "yes")]
    pub saving: bool,
    /// Anything else in the file (added by hand, or by a later version) is left as it is.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// The note went to Claude, came back, or was marked fixed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Moved {
    pub to: Status,
    /// When, with the time zone.
    pub at: String,
    /// Who closed it or sent it back, in a shared project.
    #[serde(skip_serializing_if = "nobody", deserialize_with = "person")]
    pub by: u32,
}

/// Somebody who saw the same as the one who made the note.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Also {
    #[serde(deserialize_with = "person")]
    pub by: u32,
    /// When, with the time zone.
    pub at: String,
}

/// Something you added to a note after you made it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Added {
    pub text: String,
    /// When, with the time zone.
    pub at: String,
    /// How many fixes hadn't done it by then.
    pub tries: usize,
    /// Who, in a shared project.
    #[serde(skip_serializing_if = "nobody", deserialize_with = "person")]
    pub by: u32,
}

/// A fix that didn't do it, and what you said about it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Again {
    pub fix: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub fix_branch: String,
    #[serde(skip_serializing_if = "Vec::is_empty", deserialize_with = "one_or_more")]
    pub fix_steps: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty", deserialize_with = "text")]
    pub fix_version: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub fix_picture: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub fix_video: String,
    #[serde(skip_serializing_if = "is_false", deserialize_with = "yes")]
    pub fix_is_preview: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub why_no_after: String,
    pub text: String,
    /// Who said it, in a shared project.
    #[serde(skip_serializing_if = "nobody", deserialize_with = "person")]
    pub by: u32,
    /// How it looked then, if you said it while testing a plan: files in the note's folder.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub picture: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub clip: String,
    /// How fast the app ran then, if it said so.
    #[serde(skip_serializing_if = "Performance::is_empty", deserialize_with = "performance")]
    pub performance: Performance,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde gives a reference")]
fn is_false(it: &bool) -> bool {
    !it
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde gives a reference")]
pub(crate) fn nobody(by: &u32) -> bool {
    *by == 0
}

/// Anything else than a number mustn't make the file unreadable.
pub(crate) fn person<'de, D: Deserializer<'de>>(from: D) -> Result<u32, D::Error> {
    Ok(Value::deserialize(from)?.as_u64().and_then(|by| by.try_into().ok()).unwrap_or_default())
}

/// Claude writes this by hand: anything else than `true` mustn't make the note unreadable.
fn yes<'de, D: Deserializer<'de>>(from: D) -> Result<bool, D::Error> {
    let written = Value::deserialize(from)?;
    Ok(written == true || written.as_str().is_some_and(|word| word.eq_ignore_ascii_case("true")))
}

/// Something in it that isn't as it should be mustn't make the note unreadable.
fn moment<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Moment>, D::Error> {
    Ok(serde_json::from_value(Value::deserialize(from)?).ok())
}

/// The same.
pub(crate) fn performance<'de, D: Deserializer<'de>>(from: D) -> Result<Performance, D::Error> {
    Ok(Value::deserialize(from)?.as_object().map(Performance::of).unwrap_or_default())
}

/// Claude writes this by hand: a version can look like a number, and anything else is left out.
fn text<'de, D: Deserializer<'de>>(from: D) -> Result<String, D::Error> {
    Ok(words(Some(&Value::deserialize(from)?)))
}

/// Text or a number, as one line.
pub fn words(value: Option<&Value>) -> String {
    let said = match value {
        Some(Value::String(said)) => said.clone(),
        Some(Value::Number(number)) => number.to_string(),
        _ => String::new(),
    };
    said.trim().lines().next().unwrap_or_default().trim().to_string()
}

/// The version of the app that's running, if it says one: text in the app's own words.
pub fn version_of(place: &Map<String, Value>) -> String {
    words(place.get("version"))
}

/// Claude writes this by hand: one step that isn't in a list mustn't make the note unreadable.
fn one_or_more<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Steps {
        More(Vec<String>),
        One(String),
        Other(serde::de::IgnoredAny),
    }
    Ok(match Steps::deserialize(from)? {
        Steps::More(steps) => steps,
        Steps::One(step) => vec![step],
        Steps::Other(_) => Vec::new(),
    })
}

impl Note {
    /// An AI has looked at it, or you chose.
    pub fn has_labels(&self) -> bool {
        !self.kind.is_empty() || !self.part.is_empty()
    }

    /// How fast the app ran when the person said this: what was still wrong after a fix, or else the note itself. Empty if
    /// that can't be told, as they've changed the words since.
    pub(crate) fn performance_at(&self, said: &str) -> Performance {
        let is_it = |text: &str| text.trim() == said.trim();
        let again = self.still_wrong.iter().rev().find(|again| is_it(&again.text));
        match again {
            Some(again) => again.performance.clone(),
            None if self.still_wrong.is_empty() || is_it(&self.text) => Performance::of(&self.place),
            None => Performance::default(),
        }
    }

    /// Nobody says that it's fixed.
    pub fn is_to_do(&self) -> bool {
        matches!(self.status, Status::New | Status::Claude)
    }

    /// It was made with a video, so the fix should be shown in one.
    pub fn wants_video(&self) -> bool {
        self.clip_seconds > 0.0
    }

    /// Its picture or its video is still to come. An older Dogear doesn't write down that it's saving.
    pub fn is_saving(&self, now: DateTime<Local>) -> bool {
        let has_no_clip = self.wants_video() && self.clip.is_empty() && self.problem.is_empty();
        // What you said last can be about a fix, and have a picture and a video of its own.
        let said = self.moved.last().map_or(&self.at, |moved| &moved.at);
        let is_recent =
            DateTime::parse_from_rfc3339(said).is_ok_and(|said| now.signed_duration_since(said) < COMES_WITHIN);
        (self.saving || has_no_clip) && is_recent && self.status != Status::Fixed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_with_only_some_of_it_still_reads() {
        let note: Note = serde_json::from_str(r#"{ "text": "Hi", "status": "check" }"#).unwrap();
        assert_eq!((note.text.as_str(), note.status), ("Hi", Status::Check));
    }

    #[test]
    fn what_it_doesnt_know_is_kept() {
        let note: Note = serde_json::from_str(r#"{ "text": "Hi", "position": [1, 2] }"#).unwrap();
        assert!(serde_json::to_string(&note).unwrap().contains(r#""position":[1,2]"#));
    }

    #[test]
    fn steps_read_however_claude_wrote_them() {
        let steps = |written: &str| {
            let note: Note = serde_json::from_str(&format!(r#"{{ "text": "Hi", "fixSteps": {written} }}"#)).unwrap();
            note.fix_steps
        };
        assert_eq!(steps(r#"["Pull", "Build"]"#), ["Pull", "Build"]);
        assert_eq!(steps(r#""Pull""#), ["Pull"]);
        assert!(steps("null").is_empty() && steps("7").is_empty());
    }

    #[test]
    fn a_fixs_version_reads_however_claude_wrote_it() {
        let version = |written: &str| {
            let note: Note = serde_json::from_str(&format!(r#"{{ "text": "Hi", "fixVersion": {written} }}"#)).unwrap();
            note.fix_version
        };
        assert_eq!([version(r#"" 1.5 ""#), version("1.5"), version("null"), version("[1]")], ["1.5", "1.5", "", ""]);
    }

    #[test]
    fn a_preview_reads_however_claude_wrote_it() {
        let preview = |written: &str| {
            let note: Note =
                serde_json::from_str(&format!(r#"{{ "text": "Hi", "fixIsPreview": {written} }}"#)).unwrap();
            note.fix_is_preview
        };
        assert!(preview("true") && preview(r#""true""#));
        assert!(!preview("false") && !preview("null") && !preview(r#""no""#));
    }
}
