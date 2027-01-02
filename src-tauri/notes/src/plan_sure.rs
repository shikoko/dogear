//! A command that starts something over, like `bread reset`. The app never gets one before you've said yes: a test run asks
//! once for all of its steps before it starts, and when you do a step yourself, you're asked at the command. An agent can ask
//! in its own words, with `Sure:`. These are for a step that doesn't.

use crate::plan::{Kind, Step};
use crate::plan_parts::What;

/// lib/startsOver.ts says the same.
fn starts_over(command: &str) -> bool {
    command.split_whitespace().any(|word| word.eq_ignore_ascii_case("reset"))
}

/// Gives the step a question if it needs one and has none.
pub(crate) fn ask_first(step: &mut Step) {
    if step.kind != Kind::Step || !step.sure.is_empty() {
        return;
    }
    let of_parts = step.parts.iter().filter(|part| matches!(part.what, What::Do | What::Repeat));
    let all = step.commands.iter().chain(of_parts.flat_map(|part| &part.commands));
    let mut resets: Vec<_> = all.filter(|it| starts_over(it)).map(|command| format!("`{}`", command.trim())).collect();
    resets.dedup();
    step.sure = match resets.as_slice() {
        [] => return,
        [one] => format!("{one} resets something in the app. Is that fine?"),
        several => format!("{} reset something in the app. Is that fine?", several.join(" and ")),
    };
}

#[cfg(test)]
mod tests {
    use crate::plan::read;

    fn question(step: &str) -> String {
        read(&format!("# Bread\n\n{step}")).steps().next().unwrap().sure.clone()
    }

    #[test]
    fn what_starts_something_over_is_asked_about() {
        for (step, asks) in [
            ("- Start over: `bread reset`\n", "`bread reset` resets something in the app. Is that fine?"),
            ("- Start over: `quest reset bread`\n", "`quest reset bread` resets something in the app. Is that fine?"),
            (
                "- Start over\n  Do: The quest: `Bread RESET`\n",
                "`Bread RESET` resets something in the app. Is that fine?",
            ),
            (
                "- Start over\n  Do: `bread reset`\n  Do: `day 09:00`\n  Repeat: `well reset`, 2 times\n",
                "`bread reset` and `well reset` reset something in the app. Is that fine?",
            ),
            ("- Start over\n  Sure: Is the quest done?\n  Do: `bread reset`\n", "Is the quest done?"),
            ("- Look\n  Do: `bread resets`\n  Check: `bread reset`: yes\n", ""),
            ("- Stop: Tell me about `bread reset`\n", ""),
        ] {
            assert_eq!(question(step), asks, "{step}");
        }
    }
}
