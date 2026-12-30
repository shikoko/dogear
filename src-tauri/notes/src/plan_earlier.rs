//! What you said about a test plan before it changed. When it gets a new version, or a step you've answered is changed,
//! taken out or opened again, everything you said until then is kept as words in `plans/<name>.earlier`: `1.md`, `2.md` and
//! so on. An agent can read that, so it doesn't ask you the same thing twice.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::PathBuf;

use chrono::{DateTime, Local};

use crate::error::Result;
use crate::plan::{Plan, Step};
use crate::plan_answers::{Answer, Verdict, is_same};
use crate::plan_results::{about, indented, said_by, step_in_words, title_of, whose_answer};
use crate::plans::ListedPlan;
use crate::store::{Listed, Store, write_whole};
use crate::who::Who;

/// What the folder's name ends in, after the plan's.
const EARLIER: &str = "earlier";

/// One time you tested a plan, until it changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Earlier {
    /// Names its file: "2.md".
    pub number: u32,
    pub text: String,
}

impl Earlier {
    /// Which plan it was, for which version, and until when.
    pub fn about(&self) -> &str {
        self.text.lines().next().unwrap_or_default()
    }
}

impl ListedPlan {
    /// What you said at this step, if it isn't in an earlier time already. It can be open again since.
    fn said_now(&self, step: &Step) -> Option<&Answer> {
        self.answers.get(&step.key).or_else(|| self.before.get(&step.key)).filter(|said| !said.kept)
    }

    /// What you said is about something else in the new plan: another version, or a step that isn't the same any more.
    fn is_over_with(&self, new: &Plan) -> bool {
        let is_still = |step: &Step| {
            new.steps().any(|it| {
                let same = it.is_same(step) && it.in_words(", ") == step.in_words(", ") && it.asks == step.asks;
                same && (it.again.is_empty() || it.again == step.again)
            })
        };
        let mut said = self.plan.steps().filter(|step| self.said_now(step).is_some());
        self.plan.version != new.version || !said.all(is_still)
    }
}

impl Store {
    pub(crate) fn earlier_folder(&self, project: &str, name: &str) -> Result<PathBuf> {
        Ok(self.plan_file(project, name)?.with_extension(EARLIER))
    }

    /// What's kept of the times you tested this plan before it changed, the oldest first.
    pub fn earlier(&self, project: &str, name: &str) -> Vec<Earlier> {
        let files = self.earlier_folder(project, name).ok().and_then(|folder| fs::read_dir(folder).ok());
        let read = |file: PathBuf| {
            let number = file.file_name()?.to_str()?.strip_suffix(".md")?.parse().ok()?;
            Some(Earlier { number, text: fs::read_to_string(&file).ok()? })
        };
        let mut all: Vec<_> = files.into_iter().flatten().flatten().filter_map(|file| read(file.path())).collect();
        all.sort_by_key(|it| it.number);
        all
    }

    /// Keeps what you said about a plan, if the new one is about to make it an earlier time and there's anything new in it.
    /// Whoever calls this has the turn to change the answers.
    pub(crate) fn keep_earlier(&self, project: &str, name: &str, new: &Plan, now: DateTime<Local>) -> Result<()> {
        let old = self.plan(project, name)?;
        let who = self.who(project);
        if !old.is_over_with(new) && !old.others().iter().any(|other| old.seen_by(other, &who).is_over_with(new)) {
            return Ok(());
        }
        let kept = self.earlier(project, name);
        let notes: Vec<_> = self.list().into_iter().filter(|note| note.project == project).collect();
        let said = self.given(&old).unwrap_or_default().steps;
        let runs = self.did_in_words(&old);
        let mut words: Vec<_> = in_words(&old, &said, &kept, &notes, &who, &runs).into_iter().collect();
        for other in old.others() {
            // The commands are there once, and what the others said has their names.
            words.extend(in_words(&old.seen_by(other, &who), &other.answers, &kept, &notes, &who, &BTreeMap::new()));
        }
        if words.is_empty() {
            return Ok(());
        }
        let words = words.join("\n");
        let version = Some(&old.plan.version).filter(|it| !it.is_empty()).map(|it| format!(" for {it}"));
        let (title, until) = (title_of(&old), now.format("%Y-%m-%d %H:%M"));
        let text = format!("\"{title}\"{}, until {until}\n\n{words}", version.unwrap_or_default());
        let folder = self.earlier_folder(project, name)?;
        fs::create_dir_all(&folder)?;
        let number = kept.last().map_or(1, |last| last.number + 1);
        write_whole(&folder.join(format!("{number}.md")), text.as_bytes())?;
        self.write_answers(&old, |answers| answers.keep(&old.answers))
    }
}

/// What you ticked, answered and noted since the last time that's kept. None if that's nothing. `said` is what's written
/// down, which can be about steps that the plan doesn't have any more. `notes` are the project's, and `runs` say how the
/// commands of a step went and where its pictures are.
fn in_words(
    plan: &ListedPlan,
    said: &BTreeMap<String, Answer>,
    kept: &[Earlier],
    notes: &[Listed],
    who: &Who,
    runs: &BTreeMap<String, String>,
) -> Option<String> {
    let made: Vec<&Listed> = notes.iter().filter(|it| it.note.plan == plan.name && it.unreadable.is_empty()).collect();
    let mut text = String::new();
    let mut is_new = false;
    for section in &plan.plan.sections {
        let mut lines = String::new();
        for step in &section.steps {
            let (answer, ran) = (plan.said_now(step), runs.get(&step.key));
            if answer.is_none() && (ran.is_none() || said.contains_key(&step.key)) {
                continue;
            }
            is_new |= answer.is_some();
            // That you told the agent before is only news while the plan goes on.
            let answer = answer.map(|answer| Answer { told: false, ..answer.clone() });
            let _ = write!(lines, "\n- {}", step_in_words(step, &named(step), answer.as_ref(), notes, &made, who));
            let before = answer.iter().flat_map(|answer| {
                // You can have closed the note since, somewhere else.
                let other = |it: &&Answer| !is_same((it.verdict, &it.text), (answer.verdict, &answer.text));
                answer.before.iter().chain(said.get(&step.key).filter(other))
            });
            for before in before.filter(|before| !before.kept) {
                let _ = write!(lines, "\n  Before that: {}", in_short(before, who));
            }
            if let Some(how) = ran {
                let _ = write!(lines, "\n  {}", indented(how));
            }
        }
        if !lines.is_empty() {
            let _ = write!(text, "{}:{lines}\n\n", if section.name.is_empty() { "Steps" } else { &section.name });
        }
    }
    let gone: Vec<_> = said.iter().filter(|(key, answer)| !answer.kept && plan.step(key).is_none()).collect();
    if !gone.is_empty() {
        text += "At steps that weren't in the plan any more:";
        for (key, answer) in &gone {
            let _ = write!(text, "\n- {key}: {}", in_short(answer, who));
        }
        text += "\n\n";
    }
    let is_there = |id: &str| text.contains(id) || kept.iter().any(|it| it.text.contains(id));
    let aside: Vec<_> = made.into_iter().filter(|it| !is_there(&it.id)).collect();
    if !aside.is_empty() {
        text += "Also noted on the way:";
        for it in &aside {
            let _ = write!(text, "\n- \"{}\"\n  {}", indented(&it.note.text), about(it, &it.note.text, "\n  "));
        }
        text += "\n\n";
    }
    if !is_new && gone.is_empty() && aside.is_empty() {
        return None;
    }
    let (mut open, mut earlier) = (0, 0);
    for step in plan.once_each() {
        if !plan.is_answered(step) && plan.for_each_note(step).any(|it| plan.said_now(it).is_none()) {
            open += 1;
        } else if plan.for_each_note(step).all(|it| plan.said_now(it).is_none()) {
            earlier += 1;
        }
    }
    for (count, what) in [(open, "Not answered"), (earlier, "Answered before this")] {
        if count > 0 {
            let _ = writeln!(text, "{what}: {count} step{}.", if count == 1 { "" } else { "s" });
        }
    }
    Some(format!("{}\n", text.trim_end()))
}

/// A step with what it goes by, so that it's found in the plan as it is now.
fn named(step: &Step) -> String {
    let mut words = step.in_words(", ");
    if !step.id.is_empty() {
        let _ = write!(words, " [id: {}]", step.id_to_keep());
    }
    if !step.note.is_empty() {
        let _ = write!(words, " [note: {}]", step.note);
    }
    words
}

fn in_short(said: &Answer, who: &Who) -> String {
    let by = said_by(said, who);
    match said.verdict {
        Verdict::Done if said.text.is_empty() => format!("Done{by}"),
        Verdict::Done => format!("{}: {}", whose_answer(said, who), indented(&said.text)),
        Verdict::Wrong => format!("Wrong{by}: \"{}\"", indented(&said.text)),
        Verdict::Skipped => format!("Skipped{by}"),
    }
}

#[cfg(test)]
#[path = "plan_earlier_tests.rs"]
mod tests;
