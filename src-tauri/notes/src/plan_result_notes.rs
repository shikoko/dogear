//! The notes in a test plan's results: the ones that say what's wrong at a step, and apart from them what else you noted
//! while you were testing.

use crate::note::{Note, Status};
use crate::plan::Step;
use crate::plan_answers::Answer;
use crate::plan_results::{about, indented, note_of};
use crate::plans::ListedPlan;
use crate::store::Listed;
use crate::who::Who;

/// All the notes that say what's wrong at a step. The one that went back with this answer comes first, and then the ones
/// you made there.
pub(crate) fn notes_of<'a>(step: &Step, answer: &Answer, notes: &'a [Listed], made: &[&'a Listed]) -> Vec<&'a Listed> {
    let find = |id: &String| notes.iter().find(|it| it.id == *id && it.note.is_to_do());
    let went_back = notes.iter().find(|it| it.id == step.note && went_back_with(answer, &it.note));
    let own = answer.its_notes().filter_map(find).filter(|it| went_back.is_none_or(|back| back.id != it.id));
    let all: Vec<_> = went_back.into_iter().chain(own).collect();
    if all.is_empty() { note_of(step, answer, notes, made).into_iter().collect() } else { all }
}

fn went_back_with(answer: &Answer, note: &Note) -> bool {
    note.status == Status::Claude && note.still_wrong.last().is_some_and(|again| again.text == answer.text)
}

/// What you said is wrong, line by line, with what there is to read about each note under its words.
pub(crate) fn whats_wrong(answer: &Answer, its: &[&Listed]) -> Vec<String> {
    let quoted = |text: &str| format!("\"{}\"", text.trim());
    if its.len() < 2 {
        let under = its.iter().map(|it| about(it, &answer.text, "\n"));
        return [quoted(&answer.text)].into_iter().chain(under).collect();
    }
    let says = |it: &&Listed| {
        let text = if went_back_with(answer, &it.note) { &answer.text } else { &it.note.text };
        text.trim().to_string()
    };
    let words: Vec<String> = its.iter().map(says).collect();
    let is_said = words.contains(&answer.text) || words.join("\n") == answer.text;
    let mut lines = if is_said { Vec::new() } else { vec![quoted(&answer.text)] };
    for (at, it) in its.iter().enumerate() {
        // A note that went back with what a new one says.
        if at == 0 || words[at] != words[at - 1] {
            lines.push(quoted(&words[at]));
        }
        lines.push(about(it, &words[at], "\n"));
    }
    lines
}

/// What you noted while you were testing, but for the notes in `said`, which are in the answers. Also what the agent has
/// already: it can have heard of a note by itself, and not that you were testing this.
pub(crate) fn on_the_way(plan: &ListedPlan, made: &[&Listed], said: &[&str], who: &Who) -> String {
    let is_other = |it: &&&Listed| it.unreadable.is_empty() && it.note.is_to_do() && !said.contains(&it.id.as_str());
    let one = |it: &&Listed| {
        let known = if it.note.status == Status::New { "" } else { " (I told you before)" };
        aside(plan, it, known, who) + "\n"
    };
    let words: String = made.iter().filter(is_other).map(one).collect();
    if words.is_empty() { words } else { format!("\n{ON_THE_WAY}\n{words}") }
}

pub(crate) const ON_THE_WAY: &str = "Also noted on the way, separate from the steps:";

/// One of those, and where you were when you made it.
pub(crate) fn aside(plan: &ListedPlan, it: &Listed, known: &str, who: &Who) -> String {
    let at = plan.step(&it.note.step).map(|step| format!(", made at \"{}\"", step.in_words(", ")));
    let at = at.unwrap_or_else(|| if it.note.step.is_empty() { ", not about a step".into() } else { String::new() });
    let by = who.other(it.note.by).map(|name| format!(", from {name}")).unwrap_or_default();
    format!("- \"{}\"{at}{by}{known}\n  {}", indented(&it.note.text), about(it, &it.note.text, "\n  "))
}
