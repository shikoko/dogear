//! Lines of a step that help most in a test run (test_run_steps.rs): a command whose answer is only written down, one that
//! has to say yes before anything goes on, and one to do several times. You can do each of them yourself, too. And the
//! question that a run asks you before it starts.

use crate::plan_parts::What;
use crate::plan_step::without_asides;

/// A run can't stand still for longer than this.
const LONGEST_UNTIL: u32 = 600;
/// If a plan from elsewhere doesn't say how long.
const USUAL_UNTIL: u32 = 60;
const MOST_TIMES: u32 = 50;
const LONGEST_QUESTION: usize = 200;

/// These have a command between backticks first. "Repeat: the same for the other lamp" is only words.
pub(crate) fn has_command(what: What) -> bool {
    matches!(what, What::Write | What::Until | What::Repeat)
}

/// "`bag count bread`, 5 times" as the command and what's after it.
fn apart(words: &str) -> Option<(String, &str)> {
    let (command, rest) = words.trim().strip_prefix('`')?.split_once('`')?;
    let command = command.trim();
    (!command.is_empty())
        .then(|| (command.to_string(), rest.trim_start_matches([',', ':', ' ']).trim_end_matches(['.', ' '])))
}

/// The number before the first word for a time, and how many seconds that is: "about 2 min" is 2 and 60.
pub(crate) fn time_in(words: &str) -> Option<(Option<f64>, f64)> {
    let words = words.to_lowercase();
    let mut number = None;
    for word in words.split(|it: char| !it.is_alphanumeric() && it != '.').filter(|word| !word.is_empty()) {
        // "30s" is the same as "30 s".
        let at = word.find(char::is_alphabetic).unwrap_or(word.len());
        number = word[..at].trim_matches('.').parse().ok().or(number);
        match &word[at..] {
            "s" | "sec" | "secs" | "second" | "seconds" => return Some((number, 1.0)),
            "m" | "min" | "mins" | "minute" | "minutes" => return Some((number, 60.0)),
            _ => {}
        }
    }
    None
}

/// The command of a `Write down:`.
pub(crate) fn written_in(words: &str) -> Option<String> {
    apart(words).filter(|(_, rest)| rest.is_empty()).map(|(command, _)| command)
}

/// How many seconds a `Wait until:` takes at most, if it says so and that isn't too long.
fn at_most(words: &str) -> Option<u32> {
    let (number, unit) = time_in(words)?;
    let seconds = (number? * unit).round();
    (1.0..=f64::from(LONGEST_UNTIL)).contains(&seconds).then_some(seconds as u32)
}

/// The command of a `Wait until:`, and how many seconds it has to say yes.
pub(crate) fn until_in(words: &str) -> Option<(String, u32)> {
    apart(words).map(|(command, rest)| (command, at_most(rest).unwrap_or(USUAL_UNTIL)))
}

/// The command of a `Repeat:`, and how many times.
pub(crate) fn repeat_in(words: &str) -> Option<(String, u32)> {
    let (command, rest) = apart(words)?;
    let times = rest.strip_suffix("times").or_else(|| rest.strip_suffix("Times")).unwrap_or(rest).trim();
    let times = times.parse().ok().filter(|times| (2..=MOST_TIMES).contains(times))?;
    Some((command, times))
}

/// What's wrong with one of these lines. `name` is what it starts with.
pub(crate) fn mistake(what: What, name: &str, said: &str) -> Option<String> {
    let said = without_asides(said);
    match what {
        What::Write if written_in(&said).is_none() => Some(format!(
            "Write one command of the app's own console between backticks after \"{name}:\", and nothing else, like {name}: \
             `bag count bread`."
        )),
        What::Until if apart(&said).and_then(|(_, rest)| at_most(rest)).is_none() => Some(format!(
            "Write a command that the app answers with yes or no between backticks after \"{name}:\", then a comma and how \
             long it can take, at most {} minutes, like {name}: `door is open bakery`, 2 min.",
            LONGEST_UNTIL / 60
        )),
        What::Repeat if repeat_in(&said).is_none() => Some(format!(
            "Write a command of the app's own console between backticks after \"{name}:\", then a comma and how many times, \
             from 2 to {MOST_TIMES}, like {name}: `bell ring`, 5 times."
        )),
        What::Sure if !said.ends_with('?') => {
            Some(format!("Write a question that Yes or No answers after \"{name}:\", and end it with a question mark."))
        }
        What::Sure if said.chars().count() > LONGEST_QUESTION => {
            Some(format!("Ask it in {LONGEST_QUESTION} letters or fewer."))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Step, read};
    use crate::plan_check::mistakes;
    use crate::plan_parts::Part;

    const PLAN: &str = "- Buy bread [id: bread]\n  Sure: This starts the baker's quest over. Is that fine?\n  Do: Empty your bag: `bag \
                        clear`\n  Repeat: `bread buy`, 5 times\n  Wait until: `door is open bakery`, 2 min\n  Write down: `bag count \
                        bread`\n  See: The bag is full\n";

    fn step(text: &str) -> Step {
        read(text).steps().next().unwrap().clone()
    }

    #[test]
    fn each_has_its_command_and_what_is_about_it() {
        let step = step(PLAN);
        assert_eq!(step.sure, "This starts the baker's quest over. Is that fine?");
        let of = |what: What| step.parts.iter().find(|part| part.what == what).cloned().unwrap();
        let command = |command: &str| vec![command.to_string()];
        assert_eq!(
            of(What::Repeat),
            Part { what: What::Repeat, commands: command("bread buy"), times: 5, ..Part::default() }
        );
        assert_eq!(
            of(What::Until),
            Part { what: What::Until, commands: command("door is open bakery"), seconds: 120, ..Part::default() }
        );
        assert_eq!(
            of(What::Write),
            Part { what: What::Write, commands: command("bag count bread"), ..Part::default() }
        );
        assert_eq!(step.parts.len(), 5);
        assert_eq!(mistakes(PLAN), []);
    }

    #[test]
    fn words_that_only_start_like_them_stay_words() {
        let step = step(
            "- Ring the bell\n  Repeat: the same for the other one\n  and Write down: what you hear\n  Wait until: the door opens",
        );
        assert!(step.parts.is_empty(), "{step:?}");
        assert_eq!(
            step.text,
            "Ring the bell Repeat: the same for the other one and Write down: what you hear Wait until: the door opens"
        );
    }

    #[test]
    fn what_is_wrong_in_them_is_said() {
        let of = |line: &str| {
            let all = mistakes(&format!("- Ring\n  {line}\n"));
            all.iter().map(|it| it.words.split(" after ").next().unwrap_or_default().to_string()).collect::<Vec<_>>()
        };
        for (line, words) in [
            ("Write down: `bag count bread`: 3", "Write one command of the app's own console between backticks"),
            ("Wait until: `door is open`", "Write a command that the app answers with yes or no between backticks"),
            (
                "Wait until: `door is open`, soon",
                "Write a command that the app answers with yes or no between backticks",
            ),
            (
                "Wait until: `door is open`, 11 min",
                "Write a command that the app answers with yes or no between backticks",
            ),
            ("Repeat: `bell ring`", "Write a command of the app's own console between backticks"),
            ("Repeat: `bell ring`, 51 times", "Write a command of the app's own console between backticks"),
            ("Sure: It starts over.", "Write a question that Yes or No answers"),
        ] {
            assert_eq!(of(line), [words], "{line}");
        }
        for line in
            ["Wait until: `door is open`, 90 s.", "Repeat: `bell ring`, 2", "Write down: `bag` [again: it's new]"]
        {
            assert_eq!(of(line), [""; 0], "{line}");
        }
        let two = "- Ring\n  Sure: Is it fine?\n  Sure: Really?\n- Stop: Tell me\n  Write down: `bag`\nRepeat: `bell ring`, 2 times";
        let found: Vec<_> = mistakes(two).into_iter().map(|it| (it.line, it.words)).collect();
        assert_eq!(found[0], (3, "This step asks that twice, and it can have one `Sure:`.".into()), "{found:#?}");
        assert_eq!(found[1], (5, "Only a step with something to do can have a `Write down:`.".into()), "{found:#?}");
    }

    #[test]
    fn a_plan_with_a_mistake_in_it_is_still_shown() {
        let until = step("- Wait\n  Wait until: `door is open`\n");
        assert_eq!((until.parts[0].what, until.parts[0].seconds), (What::Until, 60));
        let many = step("- Ring\n  Repeat: `bell ring`, many times\n");
        assert_eq!((many.parts[0].what, &many.parts[0].commands[..]), (What::Do, &["bell ring".to_string()][..]));
        assert_eq!(step("- Ring\n  Sure: It starts over.\n").sure, "");
    }
}
