//! How fast the app ran while a test run was at a step (test_run.rs), in its own numbers (performance.rs). It writes them
//! in its live file, and the run looks at that again and again.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::performance::{Performance, RATE, short};

/// In frames a second.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Speed {
    /// The average of the whole step.
    pub usual: f64,
    /// The slowest second of it.
    pub lowest: f64,
}

/// What the app says while it's at a step.
#[derive(Debug, Default)]
pub struct Speeds {
    sum: f64,
    count: u32,
    lowest: f64,
}

impl Speeds {
    /// `in_front` is whether the app has the keyboard, and it knows better if it says so itself. It can slow down when it
    /// hasn't, so those numbers don't count.
    pub fn take(&mut self, said: &Map<String, Value>, in_front: bool) {
        let front = said.get(crate::performance::IN_FRONT).and_then(Value::as_bool).unwrap_or(in_front);
        let Some(rate) = Performance::of(said).number(RATE).filter(|_| front) else { return };
        self.lowest = if self.count == 0 { rate } else { self.lowest.min(rate) };
        self.sum += rate;
        self.count += 1;
    }

    /// None if the app doesn't say how fast it runs.
    pub fn whole(&self) -> Option<Speed> {
        let round = |rate: f64| (rate * 10.0).round() / 10.0;
        (self.count > 0).then(|| Speed { usual: round(self.sum / f64::from(self.count)), lowest: round(self.lowest) })
    }
}

impl Speed {
    /// For an AI.
    pub(crate) fn in_words(self) -> String {
        let Self { usual, lowest } = self;
        if short(usual) == short(lowest) {
            return format!("It ran at {} frames a second", short(usual));
        }
        format!("It ran at {} frames a second on average, and {} in the slowest second", short(usual), short(lowest))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn of(all: &[(Value, bool)]) -> Option<Speed> {
        let mut speeds = Speeds::default();
        all.iter().for_each(|(said, in_front)| speeds.take(said.as_object().unwrap(), *in_front));
        speeds.whole()
    }

    #[test]
    fn a_step_has_an_average_and_its_slowest_second() {
        let rate = |rate: f64| (json!({ "framesPerSecond": rate, "gpuMs": 9 }), true);
        let speed = of(&[rate(60.0), rate(30.55), rate(61.0)]).unwrap();
        assert_eq!(speed, Speed { usual: 50.5, lowest: 30.6 });
        assert_eq!(speed.in_words(), "It ran at 50.5 frames a second on average, and 30.6 in the slowest second");
        assert_eq!(of(&[rate(60.0), rate(60.0)]).unwrap().in_words(), "It ran at 60 frames a second");
    }

    #[test]
    fn what_it_says_from_behind_another_window_does_not_count() {
        let said = json!({ "framesPerSecond": 3 });
        assert_eq!(of(&[(said.clone(), false)]), None);
        assert_eq!(of(&[(json!({ "framesPerSecond": 3, "inFront": false }), true)]), None);
        assert!(of(&[(json!({ "framesPerSecond": 60, "inFront": true }), false)]).is_some());
        assert_eq!(of(&[(json!({ "level": "Town" }), true), (json!({ "framesPerSecond": "fast" }), true)]), None);
    }
}
