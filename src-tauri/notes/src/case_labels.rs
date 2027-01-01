//! What a test case is found and sorted by (case_form.rs). An AI writes that in its text, and what you choose yourself is kept
//! apart from it, so that it stays whatever the AI writes later.

use std::fs;

use serde::{Deserialize, Serialize};

use crate::case_form::{About, labelled, read};
use crate::cases::kept;
use crate::error::{Error, Result};
use crate::labels::{parts_in, same, tidy};
use crate::store::{Store, write_whole};

/// Some of a test case's labels. None for the ones that it's not about.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CaseLabels {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    #[serde(rename = "about", skip_serializing_if = "Option::is_none")]
    pub who: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pages: Option<Vec<String>>,
}

impl CaseLabels {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// These in the place of the ones it has.
    pub(crate) fn over(&self, about: About) -> About {
        About {
            sort: self.sort.clone().unwrap_or(about.sort),
            part: self.part.clone().unwrap_or(about.part),
            who: self.who.clone().unwrap_or(about.who),
            pages: self.pages.clone().unwrap_or(about.pages),
        }
    }

    /// These, and the others for what they don't say.
    pub(crate) fn and(self, others: Self) -> Self {
        Self {
            sort: self.sort.or(others.sort),
            part: self.part.or(others.part),
            who: self.who.or(others.who),
            pages: self.pages.or(others.pages),
        }
    }

    /// Only the ones that the others don't say.
    fn but(&self, others: &Self) -> Self {
        Self {
            sort: self.sort.clone().filter(|_| others.sort.is_none()),
            part: self.part.clone().filter(|_| others.part.is_none()),
            who: self.who.clone().filter(|_| others.who.is_none()),
            pages: self.pages.clone().filter(|_| others.pages.is_none()),
        }
    }

    /// What they're called.
    pub(crate) fn names(&self) -> Vec<&'static str> {
        let all = [
            (self.sort.is_some(), "type"),
            (self.part.is_some(), "part"),
            (self.who.is_some(), "about"),
            (self.pages.is_some(), "pages"),
        ];
        all.into_iter().filter_map(|(is_said, name)| is_said.then_some(name)).collect()
    }
}

/// The word that's known already for this one, or this one.
pub(crate) fn known(all: &[String], word: &str) -> Result<String> {
    let word = tidy(word)?;
    Ok(all.iter().find(|it| same(it, &word)).cloned().unwrap_or(word))
}

impl Store {
    /// The types that a project's test cases have, the most used first.
    pub fn case_types(&self, project: &str) -> Vec<String> {
        parts_in(self.cases_of(project).into_iter().map(|case| case.about.sort))
    }

    /// The people and places that they're about.
    pub fn case_people(&self, project: &str) -> Vec<String> {
        parts_in(self.cases_of(project).into_iter().map(|case| case.about.who))
    }

    /// You chose these, so an AI doesn't change them any more.
    pub fn label_case(&self, project: &str, name: &str, labels: &CaseLabels) -> Result<()> {
        let word = |said: &Option<String>, known_ones: &dyn Fn() -> Vec<String>| {
            said.as_ref().map(|said| known(&known_ones(), said)).transpose()
        };
        let sort = word(&labels.sort, &|| self.case_types(project))?;
        let part = word(&labels.part, &|| self.parts(project))?;
        let who = word(&labels.who, &|| self.case_people(project))?;
        if let Some(name) = [("type", &sort), ("part", &part)]
            .iter()
            .find_map(|(name, said)| said.as_ref().is_some_and(String::is_empty).then_some(*name))
        {
            return Err(Error::said(format!("A test case always has a {name}.")));
        }
        {
            let _turn = self.turn_to_answer();
            self.change_kept(project, name, |kept| {
                let had = kept.yours.clone();
                kept.yours = CaseLabels { sort, part, who, pages: labels.pages.clone() }.and(had.clone());
                kept.yours != had
            })?;
        }
        // Its page is at its steps there.
        if labels.pages.is_some() { self.renew_sets(project, name, chrono::Local::now()) } else { Ok(()) }
    }

    /// An AI chose these. Gives the names of the ones that stay as they are, because you chose those yourself.
    pub(crate) fn label_case_for_you(
        &self,
        project: &str,
        name: &str,
        labels: &CaseLabels,
    ) -> Result<Vec<&'static str>> {
        let stay = {
            let _turn = self.turn_to_answer();
            let file = self.case_file(project, name)?;
            let text = fs::read_to_string(&file)?;
            let yours = kept(&file.with_extension("json"))?.yours;
            let left = labels.but(&yours);
            if !left.is_empty() {
                write_whole(&file, labelled(&text, &left.over(read(&text).about)).as_bytes())?;
            }
            let left = left.names();
            labels.names().into_iter().filter(|name| !left.contains(name)).collect()
        };
        if labels.pages.is_some() {
            self.renew_sets(project, name, chrono::Local::now())?;
        }
        Ok(stay)
    }

    /// The same part is called something else now.
    pub(crate) fn rename_part_of_cases(&self, project: &str, from: &str, to: &str) -> Result<()> {
        let _turn = self.turn_to_answer();
        for name in self.cases_of(project).into_iter().map(|it| it.name) {
            let file = self.case_file(project, &name)?;
            let text = fs::read_to_string(&file)?;
            let about = read(&text).about;
            if !about.part.is_empty() && same(&about.part, from) {
                write_whole(&file, labelled(&text, &About { part: to.into(), ..about }).as_bytes())?;
            }
            self.change_kept(project, &name, |kept| {
                let yours = kept.yours.part.as_mut().filter(|part| same(part, from) && *part != to);
                yours.map(|part| to.clone_into(part)).is_some()
            })?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "case_labels_tests.rs"]
mod tests;
