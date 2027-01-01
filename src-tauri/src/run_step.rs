//! How a test run does one step: its commands and places one after another, with a moment in between to see what each did.
//! What the app says is kept beside each. A command that it refuses doesn't stop the run, and an app that's gone does.

use std::time::Duration;

use crate::ask::Answer;
use crate::plan_compare::is_right;
use crate::test_run::{Cut, RanCommand, RanStep};
use crate::test_run_steps::Task;

/// After each command and place.
const AFTER_EACH: Duration = Duration::from_millis(1500);
/// When there's something to see.
const LOOKS: Duration = Duration::from_secs(2);
/// Before the first one, so that the film shows how it was, and after the last one.
const BEFORE: Duration = Duration::from_secs(1);
const AT_THE_END: Duration = Duration::from_secs(3);

/// What a run needs from the app it's in. Each can find out that the run is over.
pub trait InTheApp {
    /// Gives it a command, or has it go somewhere, and waits for what it says.
    fn ask(&mut self, task: &Task) -> Result<Answer, Cut>;
    fn wait(&mut self, long: Duration) -> Result<(), Cut>;
}

/// Does all of them. What happened until then is in `ran`, also if the run is over.
pub fn do_all(app: &mut impl InTheApp, tasks: &[Task], ran: &mut RanStep) -> Result<(), Cut> {
    app.wait(BEFORE)?;
    for task in tasks {
        let (command, place, should) = match task {
            Task::Wait(long) => {
                app.wait(*long)?;
                continue;
            }
            Task::Look => {
                app.wait(LOOKS)?;
                continue;
            }
            Task::Give(command) => (command, false, None),
            Task::Go(command) => (command, true, None),
            Task::Check { command, should } => (command, false, Some(should)),
        };
        let command = RanCommand { command: command.clone(), place, ..RanCommand::default() };
        match app.ask(task) {
            Ok(answer) => ran.commands.push(went(command, answer, should)),
            Err(cut) => {
                // It's the last thing that the app was asked, so it's there without an answer.
                ran.commands.push(RanCommand { should: should.cloned().unwrap_or_default(), ..command });
                return Err(cut);
            }
        }
        app.wait(AFTER_EACH)?;
    }
    app.wait(AT_THE_END)
}

fn went(command: RanCommand, answer: Answer, should: Option<&String>) -> RanCommand {
    let ran = RanCommand { should: should.cloned().unwrap_or_default(), ..command };
    match (answer, should) {
        (Answer::No(refused), _) => RanCommand { refused, ..ran },
        (Answer::Did(None), Some(_)) => {
            RanCommand { refused: "The app ran it, but it didn't say what came of it.".into(), ..ran }
        }
        (Answer::Did(Some(said)), Some(should)) => RanCommand { right: Some(is_right(should, &said)), said, ..ran },
        (Answer::Did(said), None) => RanCommand { said: said.unwrap_or_default(), ..ran },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up app that answers with these, one after another.
    struct Made {
        answers: Vec<Result<Answer, Cut>>,
        waited: Duration,
        /// It's gone after this long.
        closes: Option<Duration>,
    }

    impl InTheApp for Made {
        fn ask(&mut self, _: &Task) -> Result<Answer, Cut> {
            self.answers.remove(0)
        }

        fn wait(&mut self, long: Duration) -> Result<(), Cut> {
            self.waited += long;
            if self.closes.is_some_and(|closes| self.waited > closes) { Err(Cut::Closed) } else { Ok(()) }
        }
    }

    fn tasks() -> Vec<Task> {
        vec![
            Task::Go("go baker".into()),
            Task::Give("weather rain".into()),
            Task::Wait(Duration::from_secs(10)),
            Task::Look,
            Task::Check { command: "bag count bread".into(), should: "1".into() },
        ]
    }

    fn run(
        answers: Vec<Result<Answer, Cut>>,
        closes: Option<Duration>,
    ) -> (Result<(), Cut>, Vec<RanCommand>, Duration) {
        let (mut app, mut ran) = (Made { answers, waited: Duration::ZERO, closes }, RanStep::default());
        let ended = do_all(&mut app, &tasks(), &mut ran);
        (ended, ran.commands, app.waited)
    }

    fn did(said: &str) -> Result<Answer, Cut> {
        Ok(Answer::Did(Some(said.into())))
    }

    #[test]
    fn everything_is_done_in_order_and_a_command_that_is_refused_stops_nothing() {
        let no = Ok(Answer::No("Lantern couldn't run it: You're in the main menu.".into()));
        let (ended, ran, waited) = run(vec![Ok(Answer::Did(None)), no, did("1.0")], None);
        assert_eq!(ended, Ok(()));
        let [place, rain, bread] = &ran[..] else { panic!("{ran:?}") };
        assert!(place.place && place.refused.is_empty() && place.right.is_none());
        assert!(!rain.place && rain.refused.contains("main menu"));
        assert_eq!((bread.said.as_str(), bread.should.as_str(), bread.right), ("1.0", "1", Some(true)));
        assert_eq!(waited, BEFORE + AFTER_EACH * 3 + Duration::from_secs(10) + LOOKS + AT_THE_END);
    }

    #[test]
    fn a_check_is_wrong_or_says_nothing() {
        let fine = || Ok(Answer::Did(None));
        assert_eq!(run(vec![fine(), fine(), did("0")], None).1[2].right, Some(false));
        let silent = &run(vec![fine(), fine(), fine()], None).1[2];
        assert_eq!(silent.right, None);
        assert!(silent.refused.contains("didn't say"));
    }

    #[test]
    fn what_was_done_stays_when_the_app_is_gone() {
        let (ended, ran, _) = run(vec![did("here"), Err(Cut::Hung)], None);
        assert_eq!((ended, ran.len(), ran[1].command.as_str()), (Err(Cut::Hung), 2, "weather rain"));
        let (ended, ran, _) = run(vec![did("here"), did("wet")], Some(Duration::from_secs(8)));
        assert_eq!((ended, ran.len()), (Err(Cut::Closed), 2));
    }
}
