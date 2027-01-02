//! Saves the test cases an AI sends, and what it says about them. A new type or a new part has to be asked for by name:
//! otherwise every AI would have its own word for the same thing.

use std::collections::BTreeSet;
use std::fmt::Write;
use std::fs;

use chrono::{DateTime, Local};

use super::Server;
use super::case_inputs::{LabelCases, NewCase, OneCase, SendCases, TestAgain};
use super::case_words::{find, in_a_line, stands};
use super::labels::known_word;
use super::testing::known;
use super::wiki_send::in_its_lines;
use super::wiki_words::names;
use crate::case_check::{mistakes, wrong_pages};
use crate::case_form::{labelled, of_steps, read};
use crate::case_labels::CaseLabels;
use crate::case_results::Tested;
use crate::done::{Done, LabelledCase, SentCase};
use crate::error::{Error, Result as Went};
use crate::labels::tidy;
use crate::plan_draft::Draft;
use crate::plan_keys::normal;
use crate::plan_named::find as find_step;
use crate::plan_parts::{What, part};
use crate::plan_step::without_asides;
use crate::wiki_links::page_said;

/// The words that a project has for its test cases, and the ones to add to them.
struct Words {
    types: Vec<String>,
    parts: Vec<String>,
    people: Vec<String>,
    new_types: Vec<String>,
    new_parts: Vec<String>,
    pages: BTreeSet<String>,
}

impl Words {
    fn sort(&mut self, said: &str) -> Went<String> {
        known_word(&mut self.types, &self.new_types, said, "types")
    }

    fn part(&mut self, said: &str) -> Went<String> {
        known_word(&mut self.parts, &self.new_parts, said, "parts")
    }

    /// There can be any number of people and places, so a new one is fine.
    fn who(&mut self, said: &str) -> Went<String> {
        let who = crate::case_labels::known(&self.people, said)?;
        if !who.is_empty() && !self.people.contains(&who) {
            self.people.push(who.clone());
        }
        Ok(who)
    }
}

/// In words, each on a line of its own.
fn wrong(problem: &Error) -> String {
    format!("\n- {problem}")
}

impl Server {
    fn words_of(&self, project: &str, new_types: &[String], new_parts: &[String]) -> Went<Words> {
        let tidied = |all: &[String]| all.iter().map(|word| tidy(word)).collect::<Went<Vec<_>>>();
        Ok(Words {
            types: self.store.case_types(project),
            parts: self.store.parts(project),
            people: self.store.case_people(project),
            new_types: tidied(new_types)?,
            new_parts: tidied(new_parts)?,
            pages: self.store.page_names(project),
        })
    }

    pub(super) fn put_cases(&self, asked: &SendCases) -> Went<String> {
        let project = known(&self.store, &asked.project)?;
        let count = asked.cases.len();
        if count == 0 {
            return Err(Error::said("There are no test cases in `cases`."));
        }
        let mut words_of = self.words_of(&project, &asked.new_types, &asked.new_parts)?;
        let (at, mut done) = (Local::now(), Vec::new());
        let (mut new, mut changed, mut begun) = (Vec::<String>::new(), Vec::<String>::new(), String::new());
        let (mut left, mut not_saved) = (0, String::new());
        for (number, it) in asked.cases.iter().enumerate() {
            let case = read(&it.text);
            let went = if new.contains(&case.name) || changed.contains(&case.name) {
                Err("\n- Another one in this call has the same `Case:`. That one is saved, and not this one.".into())
            } else {
                self.put_a_case(&project, it, &mut words_of, at)
            };
            match went {
                Ok((is_new, sent)) => {
                    done.push(sent);
                    for plan in self.store.begun_with(&project, &case.name) {
                        let _ = write!(begun, "\n- `{}`, in `{}`", case.name, plan.name);
                    }
                    if is_new { &mut new } else { &mut changed }.push(case.name);
                }
                Err(words) => {
                    left += 1;
                    let name = [&case.name, &case.title].into_iter().find(|it| !it.is_empty());
                    let name = name.map_or_else(|| format!("test case {}", number + 1), |name| format!("`{name}`"));
                    let _ = write!(not_saved, "\n- {name}:{}", words.replace('\n', "\n  "));
                }
            }
        }
        if left == count {
            let none = if count == 1 {
                "The test case isn't saved".into()
            } else {
                format!("None of the {count} test cases is saved")
            };
            return Err(Error::said(format!("{none}. Put these right, and send it again:{not_saved}")));
        }
        self.did(|| Done::Cases { project: project.clone(), cases: done, at });
        let mut words = String::new();
        if left > 0 {
            let _ = write!(
                words,
                "{left} of the {count} test cases aren't saved. Put them right, and send only them again:{not_saved}\n\n"
            );
        }
        let _ = write!(words, "In Dogear, with the test cases of {project}:");
        for (which, what) in [(&new, "New"), (&changed, "Changed, with their history")] {
            if !which.is_empty() {
                let _ = write!(words, "\n- {what}: {}", names(which.iter().map(String::as_str)));
            }
        }
        if !begun.is_empty() {
            let _ =
                write!(words, "\n\nThe person is testing these now, and goes on with the steps from before:{begun}");
        }
        words += "\n\nThe person starts them when they like. If a change in the app touches what one covers, call `test_again`.";
        Ok(words)
    }

    /// Every mistake in words, each on a line of its own. True if it's a new one.
    fn put_a_case(
        &self,
        project: &str,
        asked: &NewCase,
        words_of: &mut Words,
        at: DateTime<Local>,
    ) -> Result<(bool, SentCase), String> {
        let (text, first) = self.text_of(project, asked).map_err(|problem| wrong(&problem))?;
        let mut found = in_its_lines(&mistakes(&text, &words_of.pages), &text);
        let case = read(&text);
        let mut about = case.about.clone();
        // What's wrong with a word that's missing is said already.
        for (said, its, is_type) in
            [(&case.about.sort, &mut about.sort, true), (&case.about.part, &mut about.part, false)]
        {
            if !said.is_empty() {
                let word = if is_type { words_of.sort(said) } else { words_of.part(said) };
                word.map_or_else(|problem| found += &wrong(&problem), |word| *its = word);
            }
        }
        words_of.who(&case.about.who).map_or_else(|problem| found += &wrong(&problem), |who| about.who = who);
        if !found.is_empty() {
            return Err(found);
        }
        // Only its words for them can be others.
        let text = if about == case.about { text } else { labelled(&text, &about) };
        let is_new = self.store.put_case(project, &text, first.clone(), at).map_err(|problem| wrong(&problem))?;
        Ok((is_new, SentCase { text, first }))
    }

    /// All of its text, and how its steps went if they come from a plan.
    fn text_of(&self, project: &str, asked: &NewCase) -> Went<(String, Option<Tested>)> {
        let from = asked.from_plan.trim().trim_matches(['`', '"']);
        if from.is_empty() {
            if asked.steps.is_empty() {
                return Ok((asked.text.clone(), None));
            }
            return Err(Error::said("Say in `from_plan` which plan these `steps` are in."));
        }
        if !read(&asked.text).steps.is_empty() {
            return Err(Error::said("With `from_plan` the steps come from there, so leave them out of `text`."));
        }
        let plan = self.store.plan(project, from).map_err(|_| {
            Error::said(format!(
                "There's no test plan called \"{from}\" in {project}. `read_results` gives their names."
            ))
        })?;
        let draft = Draft::new(&fs::read_to_string(&plan.file)?);
        let steps = match asked.steps.is_empty() {
            true => draft.plan.steps().collect(),
            false => {
                let one = |id: &String| {
                    find_step(&draft.plan, &normal(id))
                        .ok_or_else(|| Error::said(format!("The plan `{from}` has no step called \"{id}\".")))
                };
                asked.steps.iter().map(one).collect::<Went<Vec<_>>>()?
            }
        };
        let (mut places, mut texts, mut keys) = (Vec::new(), Vec::new(), Vec::new());
        for step in steps {
            keys.push(step.key.clone());
            // One that checks several notes is there once for each.
            if !places.contains(&step.lines) {
                places.push(step.lines.clone());
                texts.push(draft.text_of(&step.lines).lines().map(for_good).collect::<Vec<_>>().join("\n"));
            }
        }
        Ok((of_steps(&asked.text, &texts), self.store.result_in(&plan, &keys)))
    }

    pub(super) fn label_all(&self, asked: &LabelCases) -> Went<String> {
        let project = known(&self.store, &asked.project)?;
        let count = asked.cases.len();
        if count == 0 {
            return Err(Error::said("There are no test cases in `cases`."));
        }
        let mut words_of = self.words_of(&project, &asked.new_types, &asked.new_parts)?;
        let (mut done, mut yours, mut not) = (Vec::new(), String::new(), String::new());
        for it in &asked.cases {
            let mut one = || -> Went<()> {
                let name = find(&self.store, &project, &it.case)?.name;
                let said = |said: &Option<String>, word: &mut dyn FnMut(&str) -> Went<String>| {
                    said.as_ref().map(|said| word(said)).transpose()
                };
                let labels = CaseLabels {
                    sort: said(&it.sort, &mut |said| words_of.sort(said))?,
                    part: said(&it.part, &mut |said| words_of.part(said))?,
                    who: said(&it.about, &mut |said| words_of.who(said))?,
                    pages: it.pages.as_ref().map(|pages| pages.iter().map(|page| page_said(page)).collect()),
                };
                if labels.is_empty() {
                    return Err(Error::said("Say what's different: its `type`, `part`, `about` or `pages`."));
                }
                let pages = labels.pages.as_ref().filter(|_| !words_of.pages.is_empty());
                match pages.map(|pages| (pages.is_empty(), wrong_pages(pages, &words_of.pages))) {
                    Some((true, _)) => return Err(Error::said("It belongs to one page of the wiki at least.")),
                    Some((_, Some(words))) => return Err(Error::said(words)),
                    _ => {}
                }
                let stay = self.store.label_case_for_you(&project, &name, &labels)?;
                if !stay.is_empty() {
                    let _ = write!(yours, "\n- `{name}`: {}", stay.join(", "));
                }
                done.push(LabelledCase { case: name, labels });
                Ok(())
            };
            if let Err(problem) = one() {
                let _ = write!(not, "\n- `{}`: {problem}", it.case);
            }
        }
        if done.is_empty() {
            return Err(Error::said(format!("Nothing is labelled.{not}")));
        }
        let mut words = match done.len() {
            1 => "1 test case is labelled.".to_string(),
            some => format!("{some} test cases are labelled."),
        };
        self.did(|| Done::CasesLabelled { project, cases: done });
        if !yours.is_empty() {
            let _ = write!(words, "\n\nThe person chose these themselves, so they stay as they are:{yours}");
        }
        if !not.is_empty() {
            let _ = write!(words, "\n\nThese aren't. Put them right, and send only them again:{not}");
        }
        Ok(words)
    }

    pub(super) fn mark_to_test_again(&self, asked: &TestAgain) -> Went<String> {
        let project = known(&self.store, &asked.project)?;
        if asked.cases.is_empty() {
            return Err(Error::said("There are no test cases in `cases`."));
        }
        // All of them or none, as they're for one reason.
        let cases = asked.cases.iter().map(|name| find(&self.store, &project, name)).collect::<Went<Vec<_>>>()?;
        let at = Local::now();
        for it in &cases {
            self.store.test_case_again(&project, &it.name, &asked.why, at)?;
        }
        let all: Vec<_> = cases.into_iter().map(|it| it.name).collect();
        let now: Went<String> = all.iter().map(|name| Ok(in_a_line(&self.store.case(&project, name)?))).collect();
        let (why, project_too) = (asked.why.clone(), project.clone());
        self.did(|| Done::TestAgain { project: project_too, cases: all, why, at });
        let what =
            if asked.why.trim().is_empty() { "The mark is gone:" } else { "The person sees these as \"test again\":" };
        Ok(format!("{what}{}", now?))
    }

    pub(super) fn archive_a_case(&self, asked: &OneCase) -> Went<String> {
        let project = known(&self.store, &asked.project)?;
        let it = find(&self.store, &project, &asked.case)?;
        let at = Local::now();
        self.store.archive_case(&project, &it.name, Some(at))?;
        self.did(|| Done::CaseRemoved { project, case: it.name.clone(), at });
        Ok(format!(
            "The test case `{}` is in the archive with its history ({}). The person can put it back or delete it there.",
            it.name,
            stands(&it)
        ))
    }
}

/// A line of a plan's step for a test case: without the note it checks, why it was tested again and the page it's about, as
/// those are for that one time.
fn for_good(raw: &str) -> String {
    let words = raw.trim_start().trim_start_matches("- ");
    let is_command = matches!(part(words), Some((What::Run, _)));
    let bare = if is_command { raw.to_string() } else { without_asides(raw) };
    let indent = raw.len() - raw.trim_start().len();
    format!("{}{}", &raw[..indent], bare.trim())
}
