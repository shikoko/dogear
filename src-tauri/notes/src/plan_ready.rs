//! A test plan that can't be tested yet, because a fix is still being merged, say. The agent writes why, and you see that
//! instead of the steps. What you've answered in it stays.

use crate::plan::{Line, Plan, plain};
use crate::plan_head::About;
use crate::plans::ListedPlan;

/// A longer reason doesn't fit in the small box over the app.
const LONGEST: usize = 200;

impl ListedPlan {
    /// It isn't ready, and there's something left to do in it once it is.
    pub fn is_waiting(&self) -> bool {
        let is_left = || self.steps().any(|step| !self.answers.contains_key(&step.key));
        !self.plan.not_ready.is_empty() && !self.ended && !self.archived && is_left()
    }
}

/// What's wrong with why it isn't ready.
pub(crate) fn wrong_reason(why: &str) -> Option<String> {
    let (why, length) = (why.trim(), why.trim().chars().count());
    if why.is_empty() {
        return Some("Say why the plan isn't ready, in a few words, like \"a fix is being merged\".".into());
    }
    if why.lines().count() > 1 {
        return Some("Say why the plan isn't ready on one line.".into());
    }
    (length > LONGEST).then(|| {
        format!("Why it isn't ready is {length} letters long, and {LONGEST} is the most that fits over the app.")
    })
}

/// What's wrong with this line, if it says that the plan isn't ready. `at` is from 0.
pub(crate) fn mistake(line: Line, plan: &Plan, at: usize) -> Option<String> {
    let (Line::Words(words) | Line::Bullet(words)) = line else { return None };
    let words = plain(words);
    let why = words.split_once(':').filter(|(name, _)| name.trim().eq_ignore_ascii_case("not ready"))?.1;
    if why.trim().is_empty() || plan.head.place(About::NotReady).contains(&at) {
        return wrong_reason(why);
    }
    matches!(line, Line::Words(_))
        .then(|| "Write \"Not ready:\" once, under the title and before the first step.".into())
}

#[cfg(test)]
#[path = "plan_ready_tests.rs"]
mod tests;
