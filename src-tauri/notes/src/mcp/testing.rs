//! The test plans, for an AI: it sends one, and reads how it went.

use std::fmt::Write;
use std::fs;

use chrono::{DateTime, Local};

use super::pages::{AT_ONCE, project_name, start};
use super::{archive, moved, rounds, waits};
use crate::done::{Done, Seen};
use crate::error::{Error, Result};
use crate::note::{Note, Status};
use crate::plan::{self, Plan, Step};
use crate::plan_change::{Action, Change};
use crate::plan_earlier::Earlier;
use crate::plan_named::ids;
use crate::plan_testers;
use crate::plan_ways::has_an_if;
use crate::plans::ListedPlan;
use crate::settings;
use crate::store::{Listed, Store};
use crate::test_run_words;

pub fn send(store: &Store, project: &str, text: &str, now: DateTime<Local>) -> Result<String> {
    let mut mistakes = store.check_plan(project, text);
    mistakes.extend(archive::mistake(&plan::read(text)));
    if !mistakes.is_empty() {
        let mut words = "The plan isn't saved. Put these right, and send all of it again:".to_string();
        for mistake in mistakes {
            let _ = write!(words, "\n- Line {}: {}", mistake.line, mistake.words);
        }
        return Err(Error::said(words));
    }
    let old = store.replaced_by(project, &plan::read(text));
    let plan = store.add_plan(project, text, now)?;
    let (count, left) = (plan.once_each().count(), plan.left());
    let kept = if left < count { " The others keep their answers." } else { "" };
    let more = match plan.plan.count() - count {
        0 => String::new(),
        1 => " 1 more depends on what they answer.".into(),
        more => format!(" {more} more depend on what they answer."),
    };
    let mut words = format!(
        "It's in Dogear as `{}`. Steps left to do: {left} of {count}.{more}{kept} Tell the person that it's there. \
         Then call `wait_for_person` with it, and you hear by yourself when they need you. `read_results` says how it went.",
        plan.name
    );
    if plan.plan.branch.is_empty() && plan.plan.round.is_empty() {
        words += " It has no `Branch:`, so Dogear can only tell by its title that a later one is about the same work.";
    }
    words += still_over(&plan);
    words += &plan_testers::about(&plan, &store.who(project));
    if plan.is_waiting() {
        words += &format!("\n\n{}", waiting(&plan));
    } else if old.as_ref().is_some_and(ListedPlan::is_waiting) {
        words += "\n\nIt was marked as not ready. This one has no `Not ready:` line, so the person sees its steps now.";
    }
    let plans = of_project(store, project);
    words += &rounds::about(&plan, &plans);
    let notes: Vec<_> = store.list().into_iter().filter(|it| it.project == project).collect();
    words += &old.map(|old| lost(&old, &plan)).unwrap_or_default();
    words += &about_notes(&plan, &plans, &notes);
    // One that has an answer is fine as it is.
    let unwritten = |step: &&Step| !step.title.is_empty() && !plan.answers.contains_key(&step.key);
    if let Some(step) = plan.plan.steps().find(unwritten) {
        let _ = write!(
            words,
            "\n\nDogear had to take \"{}\" apart by itself. Steps like that are easier to follow with `Do:`, `Menu:`, `Wait:` \
             and `See:` on lines of their own under a short step, and each command at the end of the `Do:` it's for.",
            step.text
        );
    }
    let two_ways = |step: &&Step| has_an_if(step) && !plan.answers.contains_key(&step.key);
    if let Some(step) = plan.plan.steps().find(two_ways) {
        let _ = write!(
            words,
            "\n\n\"{}\" has an if in it. End that step with `Ask:` and a yes or no question instead, and start the steps that \
             depend on it with `If yes:` or `If no:`. Dogear then only gives them the ones that are needed.",
            step.text
        );
    }
    Ok(words)
}

/// The person ended the plan, and this changed nothing about that.
fn still_over(plan: &ListedPlan) -> &'static str {
    if plan.ended {
        "\n\nThe person ended this plan, and it stays that way: nothing in it is new to test. A new step, or \
         `[again: why]` on one, brings it back."
    } else {
        ""
    }
}

/// The person can't see its steps, because an agent said that it isn't ready.
fn waiting(plan: &ListedPlan) -> String {
    let round = if plan.plan.round.is_empty() { "" } else { ", or `change_round` for all of the round" };
    format!(
        "The person doesn't see the steps yet, only that the plan isn't ready, and why: \"{}\". Once they can test it, \
         call `change_plan` with `ready`{round}.",
        plan.plan.not_ready
    )
}

/// The steps the person had answered that aren't in the plan any more, with how to keep an answer if only the words are
/// different.
fn lost(old: &ListedPlan, new: &ListedPlan) -> String {
    let answered = |step: &&Step| old.answers.contains_key(&step.key) || old.before.contains_key(&step.key);
    let gone = |step: &&Step| !new.plan.steps().any(|it| it.is_same(step));
    let mut ids: Vec<_> = old.plan.steps().filter(answered).filter(gone).map(Step::id_to_keep).collect();
    ids.dedup();
    if ids.is_empty() {
        return String::new();
    }
    let mut words = String::from(
        "\n\nThe person had answered these steps, and the plan doesn't have them any more. `read_results` still gives what \
         they said, with `earlier`. If you only wrote one in another way, put what's here at its end and send the plan \
         again, and it has its answer again:",
    );
    for id in ids.iter().take(AT_ONCE) {
        let _ = write!(words, "\n- [id: {id}]");
    }
    if ids.len() > AT_ONCE {
        let _ = write!(words, "\n- And {} more.", ids.len() - AT_ONCE);
    }
    words
}

/// What the plan leaves out about the person's notes: the ones to check that no step has, also in the rest of its round, and
/// the ones that a step has too early. `plans` are the project's.
fn about_notes(plan: &ListedPlan, plans: &[ListedPlan], notes: &[Listed]) -> String {
    let linked: Vec<_> = plan.plan.steps().map(|step| step.note.as_str()).filter(|id| !id.is_empty()).collect();
    let round = rounds::beside(plan, plans);
    let is_in_round = |id: &str| round.iter().any(|plan| plan.plan.steps().any(|step| step.note == id));
    let is_linked = |id: &str| linked.contains(&id) || is_in_round(id);
    let of_this = |note: &Note| note.fix_branch.is_empty() || note.fix_branch == plan.plan.branch;
    let loose: Vec<_> =
        notes.iter().filter(|it| it.note.status == Status::Check && of_this(&it.note) && !is_linked(&it.id)).collect();
    let mut words = String::new();
    if !loose.is_empty() {
        let nowhere = if round.is_empty() { "no step has them" } else { "no plan of the round has them yet" };
        let _ = write!(
            words,
            "\n\nThese notes wait for the person to check them, and {nowhere}. If this build fixes one, put `[note: …]` with \
             its name at the end of the step where they'd see it, with `change_plan`:"
        );
        for it in loose.iter().take(AT_ONCE) {
            let _ = write!(words, "\n- `{}`: {}", it.id, start(&it.note.text));
        }
        if loose.len() > AT_ONCE {
            let _ = write!(words, "\n- And {} more: `list_notes` with `to_check` has them all.", loose.len() - AT_ONCE);
        }
    }
    words + &too_early(&linked, notes)
}

/// The notes that a step has before the person can see what was changed for them.
fn too_early(linked: &[&str], notes: &[Listed]) -> String {
    let early = notes.iter().filter(|it| linked.contains(&it.id.as_str()) && it.note.fix.is_empty());
    let early: Vec<_> = early.map(|it| format!("`{}`", it.id)).collect();
    if early.is_empty() {
        return String::new();
    }
    format!(
        "\n\nThe person can't see what you changed for {} yet. Call `ready_to_check` with the notes that steps check.",
        early.join(", ")
    )
}

/// Changes single steps, and says only how those are now.
pub fn change(store: &Store, project: &str, name: &str, changes: &[Change]) -> Result<(String, Done)> {
    let old = named(store, project, name)?.0;
    archive::can_change(&old, changes)?;
    let name = old.name;
    let (plan, keys) = store.change_plan(project, &name, changes, true)?;
    let (count, left) = (plan.once_each().count(), plan.left());
    let is_left = |key: &&String| !plan.answers.contains_key(*key);
    let mut words = format!("`{name}` is changed. It has {count} steps now, and {left} of them are left to do.\n");
    let mut linked = Vec::new();
    let targets = moved::targets(store, project, changes);
    for (change, keys) in changes.iter().zip(&keys) {
        let steps: Vec<_> = plan.plan.steps().filter(|step| keys.contains(&step.key)).collect();
        linked.extend(steps.iter().map(|step| step.note.as_str()).filter(|id| !id.is_empty()));
        let goes_by = steps.first().map_or(change.id.trim(), |step| step.id_to_keep());
        let _ = match (change.action, keys.iter().filter(is_left).count()) {
            (Action::Add, _) => write!(words, "\n- Added `{goes_by}`."),
            (Action::Remove, _) => write!(words, "\n- Removed `{goes_by}`."),
            (Action::Title, _) => write!(words, "\n- The title is \"{}\" now.", plan.plan.title),
            (Action::Text, _) if change.section.trim().is_empty() => {
                write!(words, "\n- Changed the text under the title.")
            }
            (Action::Text, _) => write!(words, "\n- Changed the text under \"{}\".", change.section.trim()),
            (Action::Version, _) => write!(words, "\n- The version is {} now.", plan.plan.version),
            (Action::NotReady, _) => write!(words, "\n- It's marked as not ready: {}", plan.plan.not_ready),
            (Action::Ready, _) => write!(words, "\n- It's ready to test, and the person sees its steps."),
            (Action::Round, _) => write!(words, "\n- {}", rounds::place(&plan.plan)),
            (Action::Move, _) => write!(words, "\n- {}", moved::went(&targets, change)),
            (Action::Replaced, _) => write!(words, "\n- {}", archive::is_there(&plan)),
            (Action::Replace, 0) => write!(words, "\n- Changed `{goes_by}`. It keeps its answer."),
            (Action::Replace, open) if open < keys.len() => {
                write!(words, "\n- Changed `{goes_by}`. Left to do: {open} of its {} answers.", keys.len())
            }
            (Action::Replace, _) => write!(words, "\n- Changed `{goes_by}`. It's left to do."),
        };
    }
    words += &moved::how_many(&targets);
    words += still_over(&plan);
    if plan.is_waiting() {
        words += &format!("\n\n{}", waiting(&plan));
    }
    if plan.archived && !old.archived && changes.iter().all(|change| change.action != Action::Replaced) {
        let _ = write!(words, "\n\nNo step is left in `{name}`. {}", archive::is_there(&plan));
    }
    if changes.iter().any(|change| change.action == Action::Replaced) {
        words += &archive::left_behind(store, &plan);
    }
    if changes.iter().any(|change| change.action == Action::Round) {
        words += &rounds::about(&plan, &of_project(store, project));
    }
    let notes: Vec<_> = store.list().into_iter().filter(|it| it.project == project).collect();
    let has = |plan: &Plan, note: &Listed| plan.steps().any(|step| step.note == note.id);
    let gone = notes
        .iter()
        .filter(|it| it.note.status == Status::Check && has(&old.plan, it) && !has(&plan.plan, it))
        .filter(|it| !targets.iter().any(|plan| has(&plan.plan, it)));
    let mut gone: Vec<_> = gone.collect();
    if !gone.is_empty() {
        let plans = of_project(store, project);
        gone.retain(|it| !rounds::beside(&plan, &plans).iter().any(|plan| has(&plan.plan, it)));
    }
    let gone: Vec<_> = gone.into_iter().map(|it| format!("`{}`", it.id)).collect();
    if !gone.is_empty() {
        let _ = write!(
            words,
            "\n\nNo step checks {} any more. If one still should, put `[note: …]` back at its end.",
            gone.join(", ")
        );
    }
    words += &too_early(&linked, &notes);
    Ok((words, Done::changed(project, name, changes)))
}

/// The project's, the newest first.
fn of_project(store: &Store, project: &str) -> Vec<ListedPlan> {
    store.plans().into_iter().filter(|plan| plan.project == project).collect()
}

/// The project's plan with this name, and all it has. The newest if there's no name.
pub fn named(store: &Store, project: &str, name: &str) -> Result<(ListedPlan, Vec<ListedPlan>)> {
    let name = name.trim().trim_matches(['`', '"']);
    let plans = of_project(store, project);
    let is_it = |plan: &&ListedPlan| plan.name.eq_ignore_ascii_case(name);
    let found = if name.is_empty() { rounds::newest(&plans) } else { plans.iter().find(is_it) };
    match found.cloned() {
        Some(plan) => Ok((plan, plans)),
        None if plans.is_empty() => {
            Err(Error::said(format!("There's no test plan for {project} yet. `send_plan` makes one.")))
        }
        None => Err(Error::said(format!(
            "There's no test plan called \"{name}\" for {project}. There are {}.",
            names(&plans)
        ))),
    }
}

fn names<'a>(plans: impl IntoIterator<Item = &'a ListedPlan>) -> String {
    plans.into_iter().map(|plan| format!("`{}`", plan.name)).collect::<Vec<_>>().join(", ")
}

/// With the plan as it is now, because the next one is made from it, or only with the ids of its steps. Also says what the
/// AI knows now.
pub fn results(store: &Store, project: &str, name: &str, without_text: bool) -> Result<(String, Done)> {
    let (plan, plans) = named(store, project, name)?;
    let results = store.results(project, Some(&plan.name))?;
    let text = fs::read_to_string(&plan.file)?;
    store.told_results(project, &plan.name, &results.notes)?;
    // The AI gets the results whether this works or not.
    let _ = waits::has_read(store, &plan);
    let plan_now = if without_text {
        format!("The ids of its steps, for `change_plan`:\n\n{}", ids(&plan.plan))
    } else {
        format!("The plan as it is now:\n\n{}", text.trim())
    };
    let mut words = format!("In the person's words:\n\n{}\n\n{plan_now}\n", results.text.trim());
    if !without_text && plan.plan.steps().any(|step| step.id.is_empty() && plan.answers.contains_key(&step.key)) {
        words += "\nSome steps with an answer have no `[id: …]`. To change the words of one and keep its answer, end it with \
                  `[id: …]` and its words until now.\n";
    }
    if let Some(run) = plan.run.as_ref().filter(|run| !run.is_going()) {
        let how = test_run_words::in_short(&plan, run);
        words +=
            &format!("\nDogear also did steps of it by itself, and filmed them. {how} `read_run` has the films.\n");
    }
    if plan.is_waiting() {
        words += &format!("\n{}\n", waiting(&plan));
    }
    words += &earlier_times(&store.earlier(project, &plan.name));
    words += &rounds::so_far(&plan, &plans);
    words += &archive::others(&plan, &plans);
    let seen = |id: &String| Some(Seen::of(id, &store.one(project, id).ok()?.note));
    let answers = plan.answers.iter().map(|(key, answer)| (key.clone(), (answer.verdict, answer.text.clone())));
    let told = Done::Told {
        project: project.into(),
        plan: plan.name.clone(),
        notes: results.notes.iter().filter_map(seen).collect(),
        answers: answers.collect(),
    };
    Ok((words, told))
}

/// The times they tested the plan before it changed, the newest last.
fn earlier_times(all: &[Earlier]) -> String {
    let Some((first, _)) = all.split_first() else { return String::new() };
    let mut words = String::from(
        "\nThey tested this plan before it changed, too. `earlier` with a number gives what they said then:\n",
    );
    let shown = &all[all.len().saturating_sub(AT_ONCE)..];
    if shown.len() < all.len() {
        let _ = writeln!(words, "- {} to {}: Older ones", first.number, shown[0].number - 1);
    }
    for it in shown {
        let _ = writeln!(words, "- {}: {}", it.number, it.about());
    }
    words
}

/// One of those times.
pub fn earlier(store: &Store, project: &str, name: &str, number: u32) -> Result<String> {
    let name = named(store, project, name)?.0.name;
    let all = store.earlier(project, &name);
    match all.iter().find(|it| it.number == number) {
        Some(it) => Ok(format!("In the person's words, before the plan changed:\n\n{}", it.text)),
        None if all.is_empty() => {
            Err(Error::said(format!("Nothing is kept of an earlier time for `{name}`. Its results are all there is.")))
        }
        None => Err(Error::said(format!("There's no earlier time {number} for `{name}`.\n{}", earlier_times(&all)))),
    }
}

/// A project with notes or with an app on the list, by its folder's name. The person may have given it another. A new
/// one is only for them to make.
pub fn known(store: &Store, named: &str) -> Result<String> {
    let named = named.trim();
    let settings = settings::look(store.root());
    let mut all = settings.projects(store.root());
    let folder = settings.folder_of(named).unwrap_or_else(|| named.into());
    if let Some(at) = all.iter().position(|name| name.eq_ignore_ascii_case(&folder)) {
        return Ok(all.swap_remove(at));
    }
    let all: Vec<_> = all.iter().map(|folder| project_name(folder, &settings)).collect();
    let all = if all.is_empty() { "none yet".into() } else { all.join(", ") };
    Err(Error::said(format!(
        "There's no project called \"{named}\" in Dogear. Its projects: {all}. The person adds one with its app, in \
         Dogear's settings or with the shortcut in that app."
    )))
}
