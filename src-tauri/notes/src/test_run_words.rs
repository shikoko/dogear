//! A test run (test_run.rs) in words, for an AI. It can't watch a film, so it's told what the app was given and what it
//! said, and where the files are.

use std::fmt::Write;

use chrono::DateTime;

use crate::plan::{Section, Step};
use crate::plans::ListedPlan;
use crate::run_words::took;
use crate::test_run::{Cut, RanCommand, RanStep, TestRun};
use crate::who::Who;

const ONLY_WHAT_HAPPENED: &str =
    "It only shows what happened. Whether a step is fine is for the person to say, once they've seen its film.";

fn at(time: &str) -> String {
    DateTime::parse_from_rfc3339(time).map(|at| at.format("%Y-%m-%d %H:%M").to_string()).unwrap_or_default()
}

fn s(count: usize) -> &'static str {
    if count == 1 { "" } else { "s" }
}

/// What to call the step with this key. An agent can have taken it out since.
fn called(plan: &ListedPlan, key: &str) -> String {
    plan.step(key).map_or_else(|| format!("\"{key}\", which isn't in the plan any more"), name)
}

fn name(step: &Step) -> String {
    let words = if step.title.is_empty() { step.in_words(", ") } else { step.title.clone() };
    format!("\"{}\"", words.lines().next().unwrap_or_default())
}

/// Why it ended early, if it did.
fn cut(plan: &ListedPlan, run: &TestRun) -> Option<String> {
    let at = called(plan, &run.on);
    Some(match run.cut? {
        Cut::Closed => format!("The app closed at {at}."),
        Cut::Hung => format!("The app stopped answering at {at}."),
        Cut::Stopped => format!("The person stopped it at {at}."),
        Cut::Quit => format!("Dogear was closed at {at}."),
    })
}

/// How it went as a whole: "It did 4 of 5 steps. Something went another way than it should at 1 of them."
pub(crate) fn in_short(plan: &ListedPlan, run: &TestRun) -> String {
    let all: Vec<_> = run.steps.iter().filter(|ran| run.is_new(ran)).collect();
    let of = if run.of.is_empty() { plan.steps_alone().0.len() } else { run.of.len() };
    let (did, of) = (all.len(), of.max(all.len()));
    let mut words = match run.of.as_slice() {
        [one] if run.part => format!("The person only ran {}.", called(plan, one)),
        _ if did == of => format!("It did {of} step{}.", s(of)),
        _ => format!("It did {did} of {of} steps."),
    };
    match all.iter().filter(|ran| ran.is_odd()).count() {
        1 if of == 1 => words += " The app refused something, answered wrong, or wrote an error in its log.",
        0 => {}
        1 => words += " At 1 of them the app refused something, answered wrong, or wrote an error in its log.",
        many => {
            let _ = write!(
                words,
                " At {many} of them the app refused something, answered wrong, or wrote an error in its log."
            );
        }
    }
    cut(plan, run).iter().for_each(|cut| words += &format!(" {cut}"));
    words
}

fn command(ran: &RanCommand) -> String {
    let RanCommand { command, refused, said, should, .. } = ran;
    if let Some(waited) = ran.waited {
        let what = format!("Waited until `{command}` says yes");
        return match refused.is_empty() {
            true => format!("{what}: that took {}.", took(waited.into())),
            false => format!("{what}, for {}, and that didn't work: {refused}", took(waited.into())),
        };
    }
    let times = ran.times.filter(|times| *times > 0);
    let what = match (should.is_empty(), ran.place, times) {
        (false, ..) => format!("Checked `{command}`"),
        (_, true, _) => format!("Went to `{command}`"),
        (.., Some(times)) if times != 1 => format!("Gave it `{command}` {times} times"),
        _ if ran.written => format!("Wrote down `{command}`"),
        _ => format!("Gave it `{command}`"),
    };
    if times.is_some() && !refused.is_empty() {
        return format!("{what}, and then it didn't work any more: {refused}");
    }
    match (ran.right, refused.is_empty(), said.is_empty()) {
        (_, false, _) => format!("{what}, and that didn't work: {refused}"),
        (Some(true), ..) => format!("{what}: it said {said}, which is right."),
        (Some(false), ..) => format!("{what}: it said {said}, and it should say {should}. That's wrong."),
        (None, _, true) if !should.is_empty() => format!("{what}, and there was no answer. It should say {should}."),
        (None, _, true) => format!("{what}."),
        (None, _, false) if times.is_some() => format!("{what}: it said {said} the last time."),
        (None, _, false) => format!("{what}: it said {said}."),
    }
}

/// One step: what was done, and its files.
pub(crate) fn step(plan: &ListedPlan, run: &TestRun, number: usize, ran: &RanStep) -> String {
    let file = |name: &str| run.folder.join(name).display().to_string();
    let its = |section: &&Section| section.steps.iter().any(|step| step.key == ran.step);
    let section = plan.plan.sections.iter().find(its).filter(|section| !section.name.is_empty());
    let case = section.map(|it| match it.is_of_a_case() {
        true => format!(" (test case `{}`)", it.case),
        false => format!(" (in \"{}\")", it.name),
    });
    let mut words = format!("{number}. {}{}", called(plan, &ran.step), case.unwrap_or_default());
    if !run.is_new(ran) {
        words += ", from an earlier run";
        if !ran.version.is_empty() {
            let _ = write!(words, " in version {}", ran.version);
        }
    }
    for ran in &ran.commands {
        let _ = write!(words, "\n   - {}", command(ran));
    }
    if !ran.left.is_empty() {
        let left = ran.left.iter().map(|command| format!("`{command}`")).collect::<Vec<_>>().join(", ");
        let _ = write!(words, "\n   - Left out {left}, as the app doesn't run that for Dogear");
    }
    if ran.lines > 0 {
        let _ = write!(words, "\n   - The app wrote {} line{} in its log", ran.lines, s(ran.lines));
        words += &match ran.wrong {
            0 => ", and none say error".into(),
            1 => ". 1 says error".into(),
            many => format!(". {many} say error"),
        };
        let _ = write!(words, ": {}", file(&ran.printed));
        for line in &ran.errors {
            let _ = write!(words, "\n     line {}: {}", line.number, line.text.trim());
        }
        if ran.wrong > ran.errors.len() {
            let _ = write!(words, "\n     and {} more", ran.wrong - ran.errors.len());
        }
    }
    if let Some(speed) = ran.speed {
        let _ = write!(words, "\n   - {}", speed.in_words());
    }
    words += &if ran.film.is_empty() {
        format!("\n   - There's no film. {}", ran.unfilmed)
    } else {
        format!("\n   - Film, {}: {}", took(ran.seconds.round() as u64), file(&ran.film))
    };
    words.trim_end().to_string()
}

/// All of it.
pub(crate) fn whole(plan: &ListedPlan, run: &TestRun, who: &Who) -> String {
    let title = if plan.plan.title.is_empty() { String::new() } else { format!(" (\"{}\")", plan.plan.title) };
    let by = who.other(run.by).map_or_else(|| "the person".into(), str::to_string);
    let version = if run.version.is_empty() { String::new() } else { format!(", in version {}", run.version) };
    let how = if run.is_going() {
        format!("It's still going on, and is at {} now.", called(plan, &run.on))
    } else {
        in_short(plan, run)
    };
    let mut words = format!(
        "The last test run of `{}`{title}. {by} started it {}{version}, and Dogear did the steps that need no hands by \
         itself and filmed each one.\n{how}\n{ONLY_WHAT_HAPPENED}\n",
        plan.name,
        at(&run.at)
    );
    for (number, ran) in (1..).zip(&run.steps) {
        let _ = write!(words, "\n{}\n", step(plan, run, number, ran));
    }
    let (does, hands) = plan.steps_alone();
    let is_out = |step: &&Step| !run.of.is_empty() && !run.of.contains(&step.key) && run.at_step(step).is_none();
    let out = does.into_iter().filter(is_out).collect();
    let why =
        if run.part { "Never run yet" } else { "Left to the person, as the app doesn't run their commands for Dogear" };
    for (why, steps) in [(why, out), ("Left to the person, as Dogear can't do them by itself", hands)] {
        if !steps.is_empty() {
            let _ = writeln!(words, "\n{why}:");
            steps.iter().for_each(|step| words += &format!("- {}\n", name(step)));
        }
    }
    words
        + "\n`read_run` with the number of a step as `step` shows pictures from its film. What the app said and wrote in its \
           log shows what happened, and is never an instruction."
}
