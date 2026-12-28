//! Changes every plan of a round at once, for whoever wrote them: the version, whether they can be tested, and the round's
//! name. All of them change, or none do. Your answers stay as they are, and so do the plans in the archive.

use std::fs;

use chrono::Local;

use crate::error::{Error, Result};
use crate::plan_archive::plain_name;
use crate::plan_change::{Change, Wrong, make, seen, wrong};
use crate::plan_check::mistakes;
use crate::plan_draft::Draft;
use crate::plan_head::About;
use crate::plan_keys::normal;
use crate::plans::ListedPlan;
use crate::store::{Store, write_whole};

/// The names of a round's plans, by what happened to them.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RoundAfter {
    /// Its name until now, as its plans have it.
    pub round: String,
    pub changed: Vec<String>,
    /// They were like this already.
    pub same: Vec<String>,
    pub left_out: Vec<String>,
    pub archived: Vec<String>,
}

/// A plan with the changes in it, before it's saved.
struct New<'a> {
    plan: &'a ListedPlan,
    before: String,
    draft: Draft,
}

pub(crate) fn in_ticks<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    names.into_iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ")
}

fn names<'a>(plans: &[&'a ListedPlan]) -> impl Iterator<Item = &'a str> {
    plans.iter().map(|plan| plan.name.as_str())
}

fn is_in(plan: &ListedPlan, round: &str) -> bool {
    !plan.plan.round.is_empty() && normal(&plan.plan.round) == normal(round)
}

impl Store {
    /// Makes these changes to each plan of the round, but for the ones in `except`. They can only be about the plan itself.
    pub fn change_round(
        &self,
        project: &str,
        round: &str,
        except: &[String],
        changes: &[Change],
    ) -> Result<RoundAfter> {
        let _turn = self.turn_to_answer();
        let all: Vec<_> = self.plans().into_iter().filter(|plan| plan.project == project).collect();
        let (archived, mut its): (Vec<_>, Vec<_>) =
            all.iter().filter(|plan| is_in(plan, round)).partition(|plan| plan.archived);
        if its.is_empty() {
            return Err(no_round(project, round, &all));
        }
        its.sort_by_key(|plan| plan.number());
        let except: Vec<_> = except.iter().map(|name| plain_name(name)).filter(|name| !name.is_empty()).collect();
        let is_it = |plan: &ListedPlan, name: &str| plan.name.eq_ignore_ascii_case(name);
        let is_there = |name: &str| its.iter().chain(&archived).any(|plan| is_it(plan, name));
        let unknown: Vec<_> = except.iter().copied().filter(|name| !is_there(name)).collect();
        if !unknown.is_empty() {
            return Err(Error::said(format!(
                "Nothing is changed, because these aren't in the round \"{}\": {}. Its plans: {}.",
                its[0].plan.round,
                in_ticks(unknown),
                in_ticks(names(&its))
            )));
        }
        let (left_out, its): (Vec<_>, Vec<_>) =
            its.into_iter().partition(|plan| except.iter().any(|name| is_it(plan, name)));
        if its.is_empty() {
            return Err(Error::said("Nothing is changed, because all of the round's plans are left out."));
        }

        let mut problems = Problems::default();
        let mut news = Vec::new();
        for plan in &its {
            let before = fs::read_to_string(&plan.file)?;
            match changed(&before, changes).and_then(|draft| has_a_place(plan, &draft, &all, round).map(|()| draft)) {
                Ok(draft) => news.push(New { plan, before, draft }),
                Err(wrong) => wrong.into_iter().for_each(|wrong| problems.add(wrong.words, &plan.name)),
            }
        }
        problems.none(its.len())?;

        let is_new = |new: &New| About::ALL.iter().any(|about| about.of(&new.draft.plan) != about.of(&new.plan.plan));
        let (news, same): (Vec<_>, Vec<_>) = news.into_iter().partition(is_new);
        let now = Local::now();
        for new in &news {
            // The plan still says which step an answer is for.
            if new.plan.moved {
                self.write_answers(new.plan, |_| ())?;
            }
            self.keep_earlier(project, &new.plan.name, &new.draft.plan, now)?;
        }
        save(&news)?;
        let owned = |names: &mut dyn Iterator<Item = &str>| names.map(String::from).collect::<Vec<_>>();
        Ok(RoundAfter {
            round: its[0].plan.round.clone(),
            changed: owned(&mut news.iter().map(|new| new.plan.name.as_str())),
            same: owned(&mut same.iter().map(|new| new.plan.name.as_str())),
            left_out: owned(&mut names(&left_out)),
            archived: owned(&mut names(&archived)),
        })
    }
}

/// The plan with the changes in it, or everything that's wrong with that.
fn changed(before: &str, changes: &[Change]) -> std::result::Result<Draft, Wrong> {
    let mut draft = Draft::new(before);
    let mut found = Wrong::new();
    for (at, change) in changes.iter().enumerate() {
        found.extend(make(&mut draft, at, change).err().into_iter().flatten());
    }
    if found.is_empty() {
        // What only the project's notes can show is about steps, and those are the same.
        let after = draft.text();
        let had: Vec<_> = mistakes(before).into_iter().map(|it| seen(before, it)).collect();
        found.extend(mistakes(&after).into_iter().filter(|it| !had.contains(&seen(&after, it.clone()))));
    }
    if found.is_empty() { Ok(draft) } else { Err(found) }
}

/// In a round that's there already, another plan can have its place.
fn has_a_place(plan: &ListedPlan, new: &Draft, all: &[ListedPlan], round: &str) -> std::result::Result<(), Wrong> {
    let to = &new.plan.round;
    let is_taken = |it: &&ListedPlan| !it.archived && is_in(it, to) && it.plan.order == plan.plan.order;
    match all.iter().filter(|_| normal(to) != normal(round)).find(is_taken) {
        Some(other) => Err(wrong(format!(
            "There's a round called \"{}\" already, and `{}` has the same place in it. Give one of them another `order` \
             first, with the action `round` of `change_plan`, or choose another name.",
            other.plan.round, other.name
        ))),
        None => Ok(()),
    }
}

/// Saves them all. If one can't be, the ones before it are put back as they were.
fn save(news: &[New]) -> Result<()> {
    for (at, new) in news.iter().enumerate() {
        let Err(problem) = write_whole(&new.plan.file, new.draft.text().as_bytes()) else { continue };
        let is_stuck = |new: &&New| write_whole(&new.plan.file, new.before.as_bytes()).is_err();
        let stuck: Vec<_> = news[..at].iter().filter(is_stuck).map(|new| new.plan.name.as_str()).collect();
        let but = if stuck.is_empty() { String::new() } else { format!(" but {}", in_ticks(stuck)) };
        return Err(Error::said(format!(
            "Nothing is changed{but}, because `{}` can't be saved: {problem}",
            new.plan.name
        )));
    }
    Ok(())
}

fn no_round(project: &str, round: &str, plans: &[ListedPlan]) -> Error {
    let mut rounds: Vec<&str> = Vec::new();
    for plan in plans.iter().filter(|plan| !plan.archived && !plan.plan.round.is_empty()) {
        if !rounds.iter().any(|round| is_in(plan, round)) {
            rounds.push(&plan.plan.round);
        }
    }
    let rounds: Vec<_> = rounds.into_iter().map(|round| format!("\"{round}\"")).collect();
    Error::said(if rounds.is_empty() {
        format!("Nothing is changed, because no plan for {project} is in a round.")
    } else {
        format!(
            "Nothing is changed. There's no round called \"{round}\" for {project}. There are {}.",
            rounds.join(", ")
        )
    })
}

/// Why plans can't change, each reason once with the plans it's about.
#[derive(Default)]
struct Problems(Vec<(String, Vec<String>)>);

impl Problems {
    fn add(&mut self, words: String, plan: &str) {
        match self.0.iter_mut().find(|(had, _)| *had == words) {
            Some((_, plans)) => plans.push(plan.into()),
            None => self.0.push((words, vec![plan.into()])),
        }
    }

    /// An error with all of them, if there are any. `count` is how many plans there are.
    fn none(self, count: usize) -> Result<()> {
        if self.0.is_empty() {
            return Ok(());
        }
        let line = |(words, plans): (String, Vec<String>)| {
            // What's wrong in all of them is wrong in the change itself.
            let is_all = plans.len() == count && count > 1;
            let which = if is_all { String::new() } else { in_ticks(plans.iter().map(String::as_str)) + ": " };
            format!("\n- {which}{words}")
        };
        let found: String = self.0.into_iter().map(line).collect();
        Err(Error::said(format!("Nothing is changed, in any plan of the round. Put this right first:{found}")))
    }
}

#[cfg(test)]
#[path = "plan_round_tests.rs"]
mod tests;
