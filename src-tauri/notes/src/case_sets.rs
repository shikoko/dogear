//! Testing some of a project's test cases: that's one ordinary test plan, with a part for each. So everything about testing is
//! as in any other plan: the small box, the notes, the pictures and the commands.

use std::fs;
use std::time::Duration;

use chrono::{DateTime, Local};

use crate::case_form::read as read_case;
use crate::cases::ListedCase;
use crate::error::{Error, Result};
use crate::plan::{self, Plan, Section};
use crate::plans::ListedPlan;
use crate::store::{Store, folder_name};

/// What a plan with these test cases is called.
fn title_of(cases: &[ListedCase]) -> String {
    let [first, rest @ ..] = cases else { return String::new() };
    if rest.is_empty() {
        return first.title.clone();
    }
    let count = format!("{} test cases", cases.len());
    let sort = &first.about.sort;
    let are_same = !sort.is_empty() && rest.iter().all(|it| it.about.sort.eq_ignore_ascii_case(sort));
    if are_same { format!("{sort}: {count}") } else { count }
}

fn keys_of(section: &Section) -> Vec<&str> {
    section.steps.iter().map(|step| step.key.as_str()).collect()
}

/// The names of the test cases in a plan, and what their steps go by.
fn what_is_in(plan: &Plan) -> Vec<(&str, Vec<&str>)> {
    let mut all: Vec<_> = plan.sections.iter().map(|it| (it.case.as_str(), keys_of(it))).collect();
    all.sort_unstable();
    all
}

impl Store {
    fn section_of(&self, it: &ListedCase) -> Result<String> {
        let text = fs::read_to_string(self.case_file(&it.project, &it.name)?)?;
        Ok(read_case(&text).as_section(&text, &it.about))
    }

    /// Makes a test plan of these, for this version of the app, in this order. If you're already on the same one, it's that.
    pub fn test_cases(
        &self,
        project: &str,
        names: &[String],
        version: &str,
        now: DateTime<Local>,
    ) -> Result<ListedPlan> {
        let cases = names.iter().map(|name| self.case(project, name)).collect::<Result<Vec<_>>>()?;
        if let Some(broken) = cases.iter().find(|it| !it.unreadable.is_empty() || it.steps.is_empty()) {
            return Err(Error::said(format!("\"{}\" has no steps to test.", broken.title)));
        }
        if cases.is_empty() {
            return Err(Error::said("Choose which ones to test first."));
        }
        let sections = cases.iter().map(|it| self.section_of(it)).collect::<Result<Vec<_>>>()?;
        let version = if version.is_empty() { String::new() } else { format!("Version: {version}\n") };
        let text = format!("# {}\n{version}\n{}", title_of(&cases), sections.join("\n"));
        let new = plan::read(&text);
        let is_it = |old: &ListedPlan| {
            let is_open = !old.archived && !old.is_done() && !old.is_taken();
            is_open
                && old.project == project
                && old.plan.version == new.version
                && what_is_in(&old.plan) == what_is_in(&new)
        };
        match self.plans().into_iter().find(is_it) {
            Some(old) => Ok(old),
            None => self.put_plan(&folder_name(project), &text, &new, None, now),
        }
    }

    /// A test case was written in another way, so the plans that are open get it too. One where you've begun with it keeps
    /// the steps that you're on.
    pub(crate) fn renew_sets(&self, project: &str, name: &str, now: DateTime<Local>) -> Result<()> {
        let it = self.case(project, name)?;
        let section = self.section_of(&it)?;
        let plans =
            self.plans().into_iter().filter(|plan| plan.project == project && !plan.archived && !plan.is_done());
        for plan in plans {
            let text = fs::read_to_string(&plan.file)?;
            let Some(new) = with_section(&plan, &text, name, &section).filter(|new| *new != text) else { continue };
            let (file, at) = (plan.file.clone(), fs::metadata(&plan.file)?.modified()?);
            self.put_plan(project, &new, &plan::read(&new), Some(plan), now)?;
            // It isn't a newer plan than the others for it.
            fs::OpenOptions::new().write(true).open(file)?.set_modified(at + Duration::from_millis(1))?;
        }
        Ok(())
    }

    /// The plans in which you've begun to test it, and aren't finished. They keep the steps that it had then.
    pub(crate) fn begun_with(&self, project: &str, name: &str) -> Vec<ListedPlan> {
        let is_it = |plan: &ListedPlan| {
            let mut sections = plan.plan.sections.iter().filter(|section| section.case == name);
            sections.any(|section| {
                has_begun(plan, section) && plan.steps_in(section).iter().any(|it| !plan.is_answered(it))
            })
        };
        let open = self.plans().into_iter().filter(|plan| plan.project == project && !plan.archived && !plan.is_done());
        open.filter(is_it).collect()
    }
}

fn has_begun(plan: &ListedPlan, section: &Section) -> bool {
    section.steps.iter().any(|step| {
        let is_yours = [&plan.answers, &plan.before].into_iter().any(|said| said.contains_key(&step.key));
        let is_anothers = plan.others().iter().any(|other| other.answers.contains_key(&step.key));
        is_yours || is_anothers || plan.noted.contains_key(&step.key) || plan.pictures.contains_key(&step.key)
    })
}

/// The plan's text with the test case as it is now. None if it isn't in it, or you've begun with it there.
fn with_section(plan: &ListedPlan, text: &str, name: &str, new: &str) -> Option<String> {
    let at = plan.plan.sections.iter().position(|section| section.case == name && section.is_of_a_case())?;
    let section = &plan.plan.sections[at];
    if has_begun(plan, section) {
        return None;
    }
    let lines: Vec<&str> = text.trim_start_matches('\u{feff}').lines().collect();
    let next = plan.plan.sections.get(at + 1).map_or(lines.len(), |next| next.lines.start);
    let (before, after) = (lines[..section.lines.start].join("\n"), lines[next..].join("\n"));
    let after = if after.is_empty() { after } else { format!("\n{after}\n") };
    Some(format!("{before}\n{new}{after}"))
}

#[cfg(test)]
#[path = "case_sets_tests.rs"]
pub(crate) mod tests;
