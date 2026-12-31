//! What ties a page of the wiki to its test plans: "Test this" makes one of the steps in "How it goes", without an AI, and the
//! page shows how each plan about it went.

use chrono::{DateTime, Local};

use crate::error::{Error, Result};
use crate::plan::{self, Step};
use crate::plan_keys::normal;
use crate::plans::ListedPlan;
use crate::store::{Store, folder_name};
use crate::wiki_form::{Page, What, lines_of};

impl ListedPlan {
    /// The steps to do that are about this page. They all are, if the plan is.
    pub(crate) fn steps_about(&self, page: &str) -> Vec<&Step> {
        self.steps().filter(|step| self.page_at(&step.key) == page).collect()
    }
}

/// A plan with the page's own steps, as they're written there. None if it has none.
fn plan_of(page: &Page, text: &str, version: &str) -> Option<String> {
    let lines = lines_of(text);
    let steps = page.sections.iter().filter(|section| section.what == What::Steps && !section.steps.is_empty());
    let steps: Vec<_> = steps.map(|section| lines[section.lines.clone()].join("\n").trim().to_string()).collect();
    let version = if version.is_empty() { String::new() } else { format!("Version: {version}\n") };
    let has_any = page.has_steps();
    has_any.then(|| format!("# {}\nPage: {}\n{version}\n{}\n", page.title, page.name, steps.join("\n\n")))
}

fn has_same_steps(one: &plan::Plan, other: &plan::Plan) -> bool {
    let steps = |plan: &plan::Plan| plan.steps().map(|step| normal(&step.key)).collect::<Vec<_>>();
    steps(one) == steps(other)
}

impl Store {
    /// Makes a test plan of the steps in "How it goes", for this version of the app. If you're already on one, it's that. Every
    /// other one stays as it is, so that the page can say how it went in each version.
    pub fn test_page(&self, project: &str, name: &str, version: &str, now: DateTime<Local>) -> Result<ListedPlan> {
        let text = self.page_text(project, name)?;
        let text = plan_of(&self.page(project, name)?.page, &text, version)
            .ok_or_else(|| Error::said("This page has no steps to test."))?;
        let new = plan::read(&text);
        let is_it = |old: &ListedPlan| {
            let is_open = !old.archived && !old.is_done() && !old.is_taken();
            is_open
                && old.project == project
                && (&old.plan.page, &old.plan.version) == (&new.page, &new.version)
                && has_same_steps(&old.plan, &new)
        };
        match self.plans().into_iter().find(is_it) {
            Some(old) => Ok(old),
            None => self.put_plan(&folder_name(project), &text, &new, None, now),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan_answers::Verdict;

    const PAGE: &str = "# Lamp oil\nPage: lamp-oil\nKind: Things to make\nVersion: 0.4.10\n\nYou press it from [[seeds]].\n\n\
                        ## How it goes\n- Fill a sack [id: sack]\nThere: `go field`\nSee: It's full\n### At night\n\
                        - Light the lamp [page: old-lamp]\n\n## Leads to\n- [[soap]]\n";

    fn store() -> (tempfile::TempDir, Store) {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        store.put_page("Town", PAGE, &[], Local::now()).unwrap();
        (folder, store)
    }

    #[test]
    fn a_plan_has_the_pages_steps_for_the_version_thats_running() {
        let (_folder, store) = store();
        let made = store.test_page("Town", "lamp-oil", "0.4.12", Local::now()).unwrap();
        assert_eq!((made.plan.title.as_str(), made.plan.page.as_str()), ("Lamp oil", "lamp-oil"));
        assert_eq!(made.plan.version, "0.4.12");
        let names: Vec<_> = made.plan.sections.iter().map(|section| section.name.as_str()).collect();
        assert_eq!(names, ["How it goes", "At night"]);
        let steps: Vec<_> = made.plan.steps().map(|step| (step.key.as_str(), step.parts.len())).collect();
        assert_eq!(steps, [("sack", 2), ("light the lamp", 0)]);
        assert_eq!(
            (made.page_at("sack"), made.page_at("light the lamp"), made.page_at("")),
            ("lamp-oil", "old-lamp", "lamp-oil")
        );
        assert_eq!((made.steps_about("lamp-oil").len(), made.steps_about("old-lamp").len()), (1, 1));
    }

    #[test]
    fn testing_it_again_goes_on_until_its_done_or_the_version_is_another() {
        let (_folder, store) = store();
        let test = |version: &str| store.test_page("Town", "lamp-oil", version, Local::now()).unwrap().name;
        let first = test("0.4.12");
        assert_eq!(test("0.4.12"), first);
        let second = test("0.4.13");
        assert_ne!(second, first);
        store.answer_step("Town", &second, "sack", Some((Verdict::Done, "")), true).unwrap();
        store.end_plan("Town", &second, true).unwrap();
        let third = test("0.4.13");
        assert!(third != second && third != first);
        assert_eq!(store.plans().len(), 3);
        store.put_page("Town", &PAGE.replace("Fill a sack [id: sack]", "Fill two"), &[], Local::now()).unwrap();
        assert_ne!(test("0.4.13"), third);
    }

    #[test]
    fn a_page_without_steps_cant_be_tested() {
        let (_folder, store) = store();
        store.put_page("Town", "# Ana\nPage: ana\nKind: People\n", &[], Local::now()).unwrap();
        assert!(store.test_page("Town", "ana", "", Local::now()).is_err());
        assert!(store.test_page("Town", "nobody", "", Local::now()).is_err());
    }
}
