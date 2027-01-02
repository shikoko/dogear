//! What goes back to your coding agent: how a test plan went, in words, and the notes that go with it.

use std::collections::BTreeMap;
use std::path::Path;

use chrono::DateTime;
use serde::Serialize;

use crate::error::{Error, Result};
use crate::note::Status;
use crate::plan::{Kind, Section, Step};
use crate::plan_answers::{Answer, Verdict};
use crate::plan_each_words;
use crate::plan_result_notes::{notes_of, on_the_way, whats_wrong};
use crate::plans::ListedPlan;
use crate::run_words;
use crate::runs::{commands, run_of};
use crate::store::{Listed, Store};
use crate::who::{Who, known};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Results {
    /// The plan they're about.
    pub name: String,
    pub text: String,
    /// The new notes in it. They're the agent's once it has this.
    pub notes: Vec<String>,
}

pub(crate) const START_WITH: &str =
    "Start each note with its file: note.md says where the pictures are and what to do when it's fixed.";

const LOOK_AT_THEM: &str =
    "Look at the pictures above, too. If you can't open their files, `see_pictures` takes their paths.";

impl Store {
    /// How a plan went so far. Without a name it's the project's newest.
    pub fn results(&self, project: &str, name: Option<&str>) -> Result<Results> {
        let plan = match name {
            Some(name) => self.plan(project, name)?,
            None => self
                .plans()
                .into_iter()
                .find(|plan| plan.project == project && !plan.archived)
                .ok_or_else(|| Error::said(format!("There's no test plan for {project}.")))?,
        };
        if !plan.unreadable.is_empty() {
            return Err(Error::said(plan.unreadable));
        }
        let notes: Vec<_> = self.list().into_iter().filter(|note| note.project == project).collect();
        Ok(results(&plan, &notes, &self.who(project), &self.did_in_words(&plan)))
    }

    /// How a step's commands went, by the step's key. Only for steps with one you ran.
    pub(crate) fn runs_in_words(&self, plan: &ListedPlan) -> BTreeMap<String, String> {
        let runs = self.runs(&plan.project, &plan.name);
        let in_words = |step: &Step| {
            let of_step = commands(step).filter_map(|command| run_of(&runs, step, command));
            let file = |number: u32| self.printed_file(&plan.project, &plan.name, number).unwrap_or_default();
            let words: Vec<_> = of_step.map(|run| run_words::in_words(run, &file(run.number))).collect();
            (step.key.clone(), words.join("\n"))
        };
        // Once for all the notes that a step checks.
        let steps = plan.plan.steps().filter(|step| step.is_first());
        steps.map(in_words).filter(|(_, words)| !words.is_empty()).collect()
    }
}

/// `notes` are the project's. `runs` say how the commands of a step went and where its pictures are, by its key.
fn results(plan: &ListedPlan, notes: &[Listed], who: &Who, runs: &BTreeMap<String, String>) -> Results {
    let made: Vec<&Listed> = notes.iter().filter(|it| it.note.plan == plan.name).collect();
    let finished = plan.is_finished();
    let mut text = format!(
        "Here's how the test plan \"{}\"{} went{}, from Dogear.\nThe plan: {}\n",
        title_of(plan),
        if plan.plan.version.is_empty() { String::new() } else { format!(" for {}", plan.plan.version) },
        if finished || plan.ended { "" } else { " so far" },
        plan.file.display()
    );
    if let Some(part) = plan.part.filter(|_| !plan.plan.round.is_empty()) {
        text += &format!("It's number {} in the round \"{}\".\n", part.number, plan.plan.round);
    }
    if !plan.plan.page.is_empty() {
        text += &format!("It's about the wiki's page `{}`.\n", plan.plan.page);
    }
    text += &if plan.each.is_some() { plan_each_words::tested_by(plan) } else { tested_by(plan, who) };
    if plan.ended && !finished {
        text += "I ended this plan before its last step. Go on without what says \"not yet\".\n";
    }
    for section in &plan.plan.sections {
        if plan.each.is_some() {
            text += &plan_each_words::section(plan, section, notes, &made, runs);
        } else if !plan.steps_in(section).is_empty() {
            text += &format!("\n{}\n", in_words(plan, section, notes, &made, who, runs));
        }
    }
    text += &for_git(plan);
    // The ones that say what's wrong at a step are there already.
    let its = plan.steps().filter_map(|step| Some((step, plan.answers.get(&step.key)?)));
    let theirs = plan.others().iter().flat_map(|other| plan_each_words::said_by(plan, other));
    let said: Vec<_> = its
        .chain(theirs)
        .filter(|(_, answer)| answer.verdict == Verdict::Wrong)
        .flat_map(|(step, answer)| notes_of(step, answer, notes, &made))
        .map(|it| it.id.as_str())
        .collect();
    text += &on_the_way(plan, &made, &said, who);
    let waiting = plan.steps().find(|step| !plan.ended && !plan.answers.contains_key(&step.key));
    if let Some(step) = waiting.filter(|step| step.kind == Kind::Stop) {
        text += &format!("\nI've stopped at \"{}\" Tell me when I can go on.\n", sentence(&step.text));
    }
    for (name, step) in plan.stops_of_others(who) {
        text += &format!("\n{name} has stopped at \"{}\"\n", sentence(&step.text));
    }
    if !plan.pictures.is_empty() {
        text += &format!("\n{LOOK_AT_THEM}\n");
    }
    if text.contains(&page_of(Path::new(""))) {
        text += &format!("\n{START_WITH}\n");
    }
    let new = made.iter().filter(|it| it.note.status == Status::New && it.unreadable.is_empty());
    Results { name: plan.name.clone(), text, notes: new.map(|it| it.id.clone()).collect() }
}

/// Who said how it went in a shared project, whoever began first, each with when they said the last of it. Nothing if it was
/// only you, as that's what the rest says.
fn tested_by(plan: &ListedPlan, who: &Who) -> String {
    let mut last: Vec<(Option<&str>, &str)> = Vec::new();
    for answer in plan.answers.values() {
        let name = who.other(answer.by);
        match last.iter_mut().find(|(its, _)| *its == name) {
            Some((_, at)) => *at = (*at).max(&answer.at),
            None => last.push((name, &answer.at)),
        }
    }
    let mut words = String::new();
    if last.iter().any(|(name, _)| name.is_some()) {
        last.sort_by_key(|(_, at)| *at);
        let one = |(name, at): &(Option<&str>, &str)| {
            let name = name.unwrap_or("me");
            let at =
                DateTime::parse_from_rfc3339(at).map(|at| format!(" (last answer {})", at.format("%Y-%m-%d %H:%M")));
            format!("{name}{}", at.unwrap_or_default())
        };
        words = format!("Tested by {}.\n", last.iter().map(one).collect::<Vec<_>>().join(" and "));
    }
    if let Some(held) = plan.held.as_ref().filter(|held| !held.mine && plan.is_taken()) {
        words += &format!("{} is on this plan now.\n", held.name);
    }
    words
}

/// The steps that aren't yours, as you don't do git.
fn for_git(plan: &ListedPlan) -> String {
    let steps = plan.plan.steps().filter(|step| plan.is_for_another(step) && plan.is_needed(step));
    let one = |step: &Step| {
        let how = if plan.answers.contains_key(&step.key) { "Done" } else { "Not yet" };
        format!("- {how}: {}\n", step.in_words(", "))
    };
    let words: String = steps.map(one).collect();
    let names: Vec<_> = plan.for_git.iter().map(|it| it.name.as_str()).collect();
    if words.is_empty() { words } else { format!("\nFor {}, who does git here:\n{words}", names.join(" or ")) }
}

/// What to call it.
pub(crate) fn title_of(plan: &ListedPlan) -> &str {
    let names = [&plan.plan.title, &plan.plan.branch, &plan.name];
    names.into_iter().find(|it| !it.is_empty()).map_or("", String::as_str)
}

/// The note that says what's wrong at a step: the newest made there by whoever says it, or the one it checks.
pub(crate) fn note_of<'a>(
    step: &Step,
    answer: &Answer,
    notes: &'a [Listed],
    made: &[&'a Listed],
) -> Option<&'a Listed> {
    let own = made.iter().find(|it| step.is(&it.note.step) && known(it.note.by) == known(answer.by)).copied();
    own.or_else(|| notes.iter().find(|it| !step.note.is_empty() && it.id == step.note))
}

pub(crate) fn page_of(folder: &Path) -> String {
    folder.join("note.md").display().to_string()
}

/// What stands under a note in the results: its file, how fast the app ran when the person said this, if it told Dogear, and
/// the page of the wiki that it belongs to.
/// `next` is what each new line begins with.
pub(crate) fn about(it: &Listed, said: &str, next: &str) -> String {
    let speed = it.note.performance_at(said).in_words();
    let speed = if speed.is_empty() { speed } else { format!("{next}How fast the app ran: {speed}.") };
    let page = &it.note.page;
    let page = if page.is_empty() { String::new() } else { format!("{next}It belongs to the wiki's page `{page}`.") };
    page_of(&it.folder) + &speed + &page
}

fn sentence(text: &str) -> String {
    if text.ends_with(['.', '!', '?']) { text.to_string() } else { format!("{text}.") }
}

/// A section where everything went well, or that you haven't started, takes one line. Not if you ran a command or took a picture there.
fn in_words(
    plan: &ListedPlan,
    section: &Section,
    notes: &[Listed],
    made: &[&Listed],
    who: &Who,
    runs: &BTreeMap<String, String>,
) -> String {
    let name = if section.name.is_empty() { "Steps" } else { &section.name };
    let case = section.is_of_a_case().then(|| format!("{name} (test case `{}`)", section.case));
    let name = case.as_deref().unwrap_or(name);
    let steps = plan.steps_in(section);
    let count = plan.count_in(section);
    let s = if count == 1 { "" } else { "s" };
    let answers: Vec<_> = steps.iter().map(|step| plan.answers.get(&step.key)).collect();
    let fine = |answer: &Option<&Answer>| answer.is_some_and(|it| it.verdict == Verdict::Done && it.text.is_empty());
    let ran = steps.iter().any(|step| runs.contains_key(&step.key));
    if !ran && answers.iter().all(fine) {
        return format!("{name}: all done ({count} step{s}).");
    }
    if !ran && answers.iter().all(Option::is_none) {
        return format!("{name}: not yet ({count} step{s}).");
    }
    let mut words = format!("{name}:");
    for (step, answer) in steps.into_iter().zip(answers) {
        words += &format!("\n- {}", step_in_words(step, &what_of(step), answer, notes, made, who));
        if let Some(how) = runs.get(&step.key) {
            words += &format!("\n  {}", indented(how));
        }
    }
    words
}

/// What to call a step in the results.
pub(crate) fn what_of(step: &Step) -> String {
    let words = step.in_words(", ");
    if step.of > 1 { format!("{words} [note: {}]", step.note) } else { words }
}

/// `what` is what to call the step.
pub(crate) fn step_in_words(
    step: &Step,
    what: &str,
    answer: Option<&Answer>,
    notes: &[Listed],
    made: &[&Listed],
    who: &Who,
) -> String {
    let Some(answer) = answer else {
        let again = if step.again.is_empty() { "" } else { " (to test again)" };
        return format!("Not yet{again}: {what}");
    };
    let by = said_by(answer, who);
    match (step.kind, answer.verdict) {
        (_, Verdict::Skipped) => format!("Skipped{by}: {what}"),
        (_, Verdict::Done) if answer.text.is_empty() => format!("Done{by}: {what}"),
        (Kind::Step, Verdict::Done) if !step.asks.is_empty() => {
            format!("Done{by}: {what}\n  {} {}.", step.asks, answer.text)
        }
        (_, Verdict::Done) => format!("{what}\n  {}: {}", whose_answer(answer, who), indented(&answer.text)),
        (_, Verdict::Wrong) => {
            let known = if answer.told { " (I told you before)" } else { "" };
            let why = whats_wrong(answer, &notes_of(step, answer, notes, made)).join("\n");
            format!("Wrong{by}{known}: {what}\n  {}", indented(&why))
        }
    }
}

/// Only if it's somebody else's, in a shared project.
pub(crate) fn said_by(answer: &Answer, who: &Who) -> String {
    who.other(answer.by).map(|name| format!(", says {name}")).unwrap_or_default()
}

pub(crate) fn whose_answer(answer: &Answer, who: &Who) -> String {
    who.other(answer.by).map_or("My answer".into(), |name| format!("{name}'s answer"))
}

pub(crate) fn indented(text: &str) -> String {
    text.lines().collect::<Vec<_>>().join("\n  ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::note::Note;
    use crate::runs::{Run, State};
    use chrono::Local;
    use std::io::Write;

    const PLAN: &str = "# Rain\nVersion: 0.4.12\n## Build\n- Pull\n- Build\n## Copy\n- Look only at the rain\n- Stop: Tell me it's done\n\
                        ## Walk\n- The lamps come on\n## Questions\n- Too heavy?\n- Too loud?\n";

    #[test]
    fn results_say_what_was_done_and_where_the_notes_are() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        let name = store.add_plan("Town", PLAN, Local::now()).unwrap().name;
        let answer = |key: &str, verdict, text: &str| {
            store.answer_step("Town", &name, key, Some((verdict, text)), true).unwrap();
        };
        let note = |text: &str, step: &str| {
            let note = Note { text: text.into(), plan: name.clone(), step: step.into(), ..Note::default() };
            store.create("Town", &note, Local::now()).unwrap().id
        };
        answer("pull", Verdict::Done, "");
        answer("build", Verdict::Done, "");
        answer("look only at the rain", Verdict::Wrong, "It rains inside");
        let inside = note("It rains inside", "look only at the rain");
        let dog = note("The dog is gone", "build");
        store.create("Town", &Note { text: "Another day".into(), ..Note::default() }, Local::now()).unwrap();

        let results = store.results("Town", None).unwrap();
        for words in [
            "\"Rain\" for 0.4.12 went so far",
            "Build: all done (2 steps).",
            "- Wrong: Look only at the rain\n  \"It rains inside\"\n",
            "- Not yet: Tell me it's done\n",
            "Walk: not yet (1 step).",
            "Also noted on the way, separate from the steps:\n- \"The dog is gone\", made at \"Build\"\n",
            "I've stopped at \"Tell me it's done.\" Tell me when I can go on.",
            START_WITH,
        ] {
            assert!(results.text.contains(words), "{words}\n\n{}", results.text);
        }
        assert!(results.text.contains(&page_of(&folder.path().join("Town").join(&inside))));
        assert!(!results.text.contains("Another day"));
        assert_eq!(results.notes.len(), 2);
        assert!(results.notes.contains(&inside) && results.notes.contains(&dog));

        store.told_results("Town", &name, &results.notes).unwrap();
        answer("tell me it's done", Verdict::Done, "");
        answer("the lamps come on", Verdict::Done, "");
        answer("too heavy?", Verdict::Done, "No,\nbut dark");
        answer("too loud?", Verdict::Skipped, "");
        let results = store.results("Town", Some(&name)).unwrap();
        for words in [
            "\"Rain\" for 0.4.12 went, from Dogear",
            "- Wrong (I told you before): Look only",
            "- Too heavy?\n  My answer: No,\n  but dark\n- Skipped: Too loud?",
            "- \"The dog is gone\", made at \"Build\" (I told you before)\n",
        ] {
            assert!(results.text.contains(words), "{words}\n\n{}", results.text);
        }
        assert!(!results.text.contains("I've stopped") && results.notes.is_empty());
    }

    #[test]
    fn a_note_a_step_checks_is_named_when_its_still_wrong() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        let id = store.create("Town", &Note { text: "Bench".into(), ..Note::default() }, Local::now()).unwrap().id;
        store.change("Town", &id, |note| (note.status, note.fix) = (Status::Check, "Moved".into())).unwrap();
        let name = store.add_plan("Town", &format!("- The bench [note: {id}]"), Local::now()).unwrap().name;
        store.answer_step("Town", &name, "the bench", Some((Verdict::Wrong, "Still there")), true).unwrap();
        let results = store.results("Town", Some(&name)).unwrap();
        assert!(
            results.text.contains(&format!("\"Still there\"\n  {}", page_of(&folder.path().join("Town").join(&id))))
        );
        assert!(results.notes.is_empty(), "it's with the agent already");
    }

    #[test]
    fn a_command_you_ran_is_there_with_what_it_printed() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        let plan = "- Pull and build\n  Run: git pull\n  Run: npm run build\n## Walk\n- Look";
        let name = store.add_plan("Town", plan, Local::now()).unwrap().name;
        for (command, state, printed) in
            [("npm run build", State::Failed, "error: no\n"), ("git pull", State::Worked, "")]
        {
            let run = Run { step: "pull and build".into(), command: command.into(), ..Run::default() };
            let (run, mut file) = store.start_run("Town", &name, run).unwrap();
            file.write_all(printed.as_bytes()).unwrap();
            let lines = printed.lines().count();
            store.end_run("Town", &name, &Run { state, seconds: 3, lines, folder: "D:\\Town".into(), ..run }).unwrap();
        }
        let results = store.results("Town", Some(&name)).unwrap();
        let steps = "- Not yet: Pull and build\n  `git pull` worked, in 3 s.\n  It printed nothing.\n  \
                     `npm run build` failed after 3 s, in D:\\Town.\n  It printed:\n    error: no\n";
        assert!(results.text.contains(steps), "{}", results.text);
        assert!(results.text.contains("Walk: not yet"));
        store.answer_step("Town", &name, "pull and build", Some((Verdict::Done, "")), true).unwrap();
        assert!(
            store.results("Town", Some(&name)).unwrap().text.contains("- Done: Pull and build\n  `git pull` worked")
        );
    }

    #[test]
    fn there_are_no_results_without_a_plan() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        assert_eq!(store.results("Town", None).unwrap_err().to_string(), "There's no test plan for Town.");
    }
}
