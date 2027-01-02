//! How a test run does one step: its commands and places one after another, with a moment in between to see what each did.
//! What the app says is kept beside each. A command that it refuses doesn't stop the run, and neither does one that never
//! says yes. An app that's gone does.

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
/// Between two times of the same command.
const AGAIN: Duration = Duration::from_millis(500);
/// Before it's asked once more whether it says yes now.
const ASKS_EVERY: Duration = Duration::from_secs(1);

/// What a run needs from the app it's in. Each can find out that the run is over.
pub trait InTheApp {
    /// Gives it a command, or has it go somewhere, and waits for what it says.
    fn ask(&mut self, task: &Task) -> Result<Answer, Cut>;
    fn wait(&mut self, long: Duration) -> Result<(), Cut>;
    /// How long this step has taken until now.
    fn so_far(&self) -> Duration;
    /// It's at this now, or has done what it was at if there's none. For whoever looks at it meanwhile.
    fn tells(&mut self, _: Option<&Task>, _: &RanStep) {}
}

/// Does all of them. What happened until then is in `ran`, also if the run is over.
pub fn do_all(app: &mut impl InTheApp, tasks: &[Task], ran: &mut RanStep) -> Result<(), Cut> {
    app.wait(BEFORE)?;
    for task in tasks {
        match task {
            Task::Wait(long) => {
                app.tells(Some(task), ran);
                app.wait(*long)?;
                app.tells(None, ran);
                continue;
            }
            Task::Look => {
                app.wait(LOOKS)?;
                continue;
            }
            _ => {}
        }
        app.tells(Some(task), ran);
        // If the app is gone meanwhile, the last thing that it was asked is there without an answer.
        let mut it = RanCommand { command: task.command().cloned().unwrap_or_default(), ..RanCommand::default() };
        let did = match task {
            Task::Until { most, .. } => until(app, task, *most, &mut it),
            Task::Repeat { times, .. } => repeat(app, task, *times, &mut it),
            _ => once(app, task, &mut it),
        };
        ran.commands.push(it);
        app.tells(None, ran);
        did?;
        app.wait(AFTER_EACH)?;
    }
    app.wait(AT_THE_END)
}

const SAID_NOTHING: &str = "The app ran it, but it didn't say what came of it.";

fn once(app: &mut impl InTheApp, task: &Task, it: &mut RanCommand) -> Result<(), Cut> {
    it.place = matches!(task, Task::Go(_));
    it.written = matches!(task, Task::Write(_));
    if let Task::Check { should, .. } = task {
        it.should.clone_from(should);
    }
    match app.ask(task)? {
        Answer::No(why) => it.refused = why,
        Answer::Did(None) if it.written || !it.should.is_empty() => it.refused = SAID_NOTHING.into(),
        Answer::Did(said) => it.said = said.unwrap_or_default(),
    }
    if !it.should.is_empty() && it.refused.is_empty() {
        it.right = Some(is_right(&it.should, &it.said));
    }
    Ok(())
}

/// Asks again and again until the app says yes. It can also refuse for a while, as one does that's still loading.
fn until(app: &mut impl InTheApp, task: &Task, most: Duration, it: &mut RanCommand) -> Result<(), Cut> {
    let since = app.so_far();
    loop {
        let answer = app.ask(task);
        let took = app.so_far().saturating_sub(since);
        it.waited = Some(took.as_secs() as u32);
        let not_yet = match answer? {
            Answer::Did(Some(said)) if is_right("yes", &said) => {
                it.said = said;
                return Ok(());
            }
            Answer::Did(Some(said)) => format!("It still said {said}."),
            Answer::Did(None) => {
                it.refused = SAID_NOTHING.into();
                return Ok(());
            }
            Answer::No(why) => why,
        };
        if took >= most {
            it.refused = not_yet;
            return Ok(());
        }
        app.wait(ASKS_EVERY.min(most.saturating_sub(took)))?;
    }
}

/// It stops at the first time that the app refuses.
fn repeat(app: &mut impl InTheApp, task: &Task, times: u32, it: &mut RanCommand) -> Result<(), Cut> {
    for did in 0..times {
        it.times = Some(did);
        if did > 0 {
            app.wait(AGAIN)?;
        }
        match app.ask(task)? {
            Answer::Did(said) => it.said = said.unwrap_or_default(),
            Answer::No(why) => {
                it.refused = why;
                return Ok(());
            }
        }
    }
    it.times = Some(times);
    Ok(())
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

        fn so_far(&self) -> Duration {
            self.waited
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
        run_these(&tasks(), answers, closes)
    }

    fn run_these(
        tasks: &[Task],
        answers: Vec<Result<Answer, Cut>>,
        closes: Option<Duration>,
    ) -> (Result<(), Cut>, Vec<RanCommand>, Duration) {
        let (mut app, mut ran) = (Made { answers, waited: Duration::ZERO, closes }, RanStep::default());
        let ended = do_all(&mut app, tasks, &mut ran);
        (ended, ran.commands, app.waited)
    }

    fn no(why: &str) -> Result<Answer, Cut> {
        Ok(Answer::No(why.into()))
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

    #[test]
    fn nothing_goes_on_until_the_app_says_yes() {
        let tasks = [Task::Until { command: "door is open".into(), most: Duration::from_secs(5) }];
        let (ended, ran, waited) = run_these(&tasks, vec![no("It's loading."), did("no"), did("Yes")], None);
        assert_eq!((ended, ran.len()), (Ok(()), 1));
        assert_eq!((ran[0].waited, ran[0].said.as_str(), ran[0].refused.as_str()), (Some(2), "Yes", ""));
        assert_eq!(waited, BEFORE + ASKS_EVERY * 2 + AFTER_EACH + AT_THE_END);
        let (ended, ran, _) = run_these(&tasks, (0..6).map(|_| did("no")).collect(), None);
        assert_eq!((ended, ran[0].waited, ran[0].refused.as_str()), (Ok(()), Some(5), "It still said no."));
        // One that says nothing never will.
        let (_, ran, _) = run_these(&tasks, vec![Ok(Answer::Did(None))], None);
        assert_eq!((ran[0].waited, ran[0].refused.as_str()), (Some(0), SAID_NOTHING));
        let (ended, ran, _) = run_these(&tasks, vec![did("no"), Err(Cut::Hung)], None);
        assert_eq!((ended, ran[0].waited), (Err(Cut::Hung), Some(1)));
    }

    #[test]
    fn a_command_is_given_several_times_until_it_is_refused() {
        let tasks = [Task::Repeat { command: "bell ring".into(), times: 3 }, Task::Write("bell count".into())];
        let (_, ran, waited) = run_these(&tasks, vec![did("a"), did("b"), did("c"), did("3")], None);
        assert_eq!((ran[0].times, ran[0].said.as_str(), ran[0].refused.as_str()), (Some(3), "c", ""));
        assert!(ran[1].written && ran[1].said == "3" && ran[1].right.is_none());
        assert_eq!(waited, BEFORE + AGAIN * 2 + AFTER_EACH * 2 + AT_THE_END);
        let (ended, ran, _) = run_these(&tasks, vec![did("a"), no("The rope broke."), Ok(Answer::Did(None))], None);
        assert_eq!((ended, ran[0].times, ran[0].refused.as_str()), (Ok(()), Some(1), "The rope broke."));
        assert_eq!((ran[1].refused.as_str(), ran.len()), (SAID_NOTHING, 2));
    }
}
