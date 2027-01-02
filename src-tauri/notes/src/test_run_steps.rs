//! What Dogear does by itself at each step of a test run: the commands for the app's own console, the places and the
//! checks, in their order. What needs your hands, and a command for a terminal, is left out.

use std::time::Duration;

use crate::plan::Step;
use crate::plan_parts::What;
use crate::plans::ListedPlan;

/// If the step doesn't say how long something takes.
const A_MOMENT: Duration = Duration::from_secs(5);
const A_WHILE: Duration = Duration::from_secs(60);
/// The most it waits, whatever the step says.
const LONGEST_WAIT: Duration = Duration::from_secs(180);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Task {
    /// A command for the app.
    Give(String),
    /// A place to go to.
    Go(String),
    Check {
        command: String,
        should: String,
    },
    Wait(Duration),
    /// There's something to see now, so the film goes on for a moment.
    Look,
}

/// How long "a few seconds", "about 30 s" or "2 min" is.
fn long(words: &str) -> Duration {
    let words = words.to_lowercase();
    let letters = |it: char| it.is_alphabetic();
    let mut number: Option<f64> = None;
    for word in words.split(|it: char| !it.is_alphanumeric() && it != '.').filter(|word| !word.is_empty()) {
        // "30s" is the same as "30 s".
        let at = word.find(letters).unwrap_or(word.len());
        number = word[..at].trim_matches('.').parse().ok().or(number);
        let unit = match &word[at..] {
            "s" | "sec" | "secs" | "second" | "seconds" => 1.0,
            "m" | "min" | "mins" | "minute" | "minutes" => 60.0,
            _ => continue,
        };
        let a_few = if unit > 1.0 { A_WHILE } else { A_MOMENT };
        let long = number.and_then(|number| Duration::try_from_secs_f64(number * unit).ok());
        return long.unwrap_or(a_few).min(LONGEST_WAIT);
    }
    A_MOMENT
}

impl Task {
    /// What it gives to the app, if it does.
    pub fn command(&self) -> Option<&String> {
        match self {
            Self::Give(command) | Self::Go(command) | Self::Check { command, .. } => Some(command),
            Self::Wait(_) | Self::Look => None,
        }
    }
}

/// What the app does of these, and the commands that it doesn't run. Nothing if it does none: then it's for your hands.
pub fn done_by(tasks: Vec<Task>, does: impl Fn(&Task) -> bool) -> (Vec<Task>, Vec<String>) {
    let (does, left): (Vec<_>, Vec<_>) = tasks.into_iter().partition(|task| task.command().is_none() || does(task));
    let left = left.iter().filter_map(Task::command).cloned().collect();
    (if does.iter().any(|task| task.command().is_some()) { does } else { Vec::new() }, left)
}

/// All of it. Empty if there's nothing in the step that Dogear can do.
pub fn tasks(step: &Step) -> Vec<Task> {
    let mut all: Vec<_> = step.commands.iter().cloned().map(Task::Give).collect();
    for part in &step.parts {
        let commands = part.commands.iter().cloned();
        match part.what {
            What::Do => all.extend(commands.map(Task::Give)),
            What::There => all.extend(commands.map(Task::Go)),
            What::Check => all.extend(commands.map(|command| Task::Check { command, should: part.text.clone() })),
            What::Wait => all.push(Task::Wait(long(&part.text))),
            What::See | What::Picture => all.push(Task::Look),
            _ => {}
        }
    }
    done_by(all, |_| true).0
}

impl ListedPlan {
    /// The steps that a test run does, in order, and the ones that are left to you.
    pub fn steps_alone(&self) -> (Vec<&Step>, Vec<&Step>) {
        self.once_each().partition(|step| !tasks(step).is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::read;

    #[test]
    fn a_step_says_how_long_to_wait() {
        for (words, seconds) in [
            ("10 s", 10.0),
            ("about 30 seconds", 30.0),
            ("2 min", 120.0),
            ("1.5 minutes", 90.0),
            ("45s", 45.0),
            ("a few seconds", 5.0),
            ("a few minutes", 60.0),
            ("until the baker wakes up", 5.0),
            ("one game day", 5.0),
            ("2 hours", 5.0),
            ("90 minutes", 180.0),
            ("9999999999999999999999999 s", 5.0),
        ] {
            assert_eq!(long(words).as_secs_f64(), seconds, "{words}");
        }
    }

    #[test]
    fn it_does_what_needs_no_hands() {
        let plan = read(
            "# Rain\n\n- The baker [id: baker]\n  There: `go baker`\n  Do: Make it rain: `weather rain`\n  Wait: 10 s\n  \
             See: Ana goes in\n  Check: `bag count bread`: 1\n- Look up [id: up]\n  Wait: 10 s\n  See: Clouds\n\
             - Build it [id: build]\n  Run: `npm run build`\n- Talk to Ana [id: talk]\n  Menu: Town > Talk\n",
        );
        let all: Vec<_> = plan.steps().map(tasks).collect();
        let [go, rain] = [Task::Go("go baker".into()), Task::Give("weather rain".into())];
        let check = Task::Check { command: "bag count bread".into(), should: "1".into() };
        assert_eq!(all[0], [go, rain, Task::Wait(Duration::from_secs(10)), Task::Look, check]);
        assert!(all[1..].iter().all(Vec::is_empty), "{all:?}");
    }

    #[test]
    fn what_the_app_does_not_run_is_left_out() {
        let give = |command: &str| Task::Give(command.into());
        let all = vec![give("fps on"), Task::Wait(A_MOMENT), give("weather rain"), give("fps off")];
        let runs = |task: &Task| task.command().is_some_and(|it| it.starts_with("weather"));
        let (does, left) = done_by(all.clone(), runs);
        assert_eq!(does, [Task::Wait(A_MOMENT), give("weather rain")]);
        assert_eq!(left, ["fps on", "fps off"]);
        assert_eq!(done_by(all, |_| false).0, []);
    }
}
