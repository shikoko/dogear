//! The tools for test plans: an AI sends one, changes it, and reads how it went.

use chrono::Local;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::service::RequestContext;
use rmcp::{RoleServer, tool, tool_router};

use super::cloud_words::in_the_cloud;
use super::inputs::{ChangePlan, ChangeRound, ReadResults, SendPlan};
use super::{Server, in_words, rounds, testing};
use crate::done::Done;
use crate::error;

#[tool_router(router = plan_tools, vis = "pub(super)")]
impl Server {
    /// Gives the person a test plan in Dogear: what to try in what you built. A mistake saves nothing, and this says
    /// where.
    ///
    /// ```markdown
    /// # Rainy evenings
    /// Branch: feature/rainy-evenings
    /// Version: 0.4.12
    ///
    /// It can rain now. Look at the lamps.
    ///
    /// ## Build
    /// - Pull and build
    ///   Needs: closed Town.exe
    ///   Run: git pull && npm run build
    ///   Ask: Did it work?
    /// - If no: Build it in the editor
    /// - Commit the build
    ///   Commit: new feature/rain-build
    /// - Stop: Tell me it's done
    ///
    /// ## The old well
    /// - Draw water [id: well] [note: 2026-12-24 184210 the-bucket-is-empty]
    ///   There: `go 120 40 8`
    ///   Menu: Tools > Lower the Bucket
    ///   See: It comes up full
    ///   Check: `well depth`: 4
    ///
    /// ## Questions
    /// - Is the rain too heavy?
    /// ```
    ///
    /// - Under the title, say what's new and what to look at.
    /// - Each list item is a step: one thing to test, briefly. Under it, in order: `Do:` is one action,
    ///   `Menu:` the way through a menu, `Wait:` how long, `See:` one thing to see, and `Picture:` a picture you need.
    /// - A command goes between backticks at the end of the step or the `Do:` it's for. `Check:` is one that answers, with what
    ///   it should say. `plan` has `Write down:`, `Wait until:`, `Repeat:` and `Sure:`.
    /// - `There:` is the command to a place. `go` is refused anywhere else.
    /// - `Run:` is for a terminal in the project's folder, without backticks. It must end by itself. They run it, and
    ///   `read_results` has the errors. `Needs:` above it must be true first.
    /// - `Ask:` is a yes or no question. A step with `If yes:` or `If no:` is only for that answer.
    /// - `Commit:` is the branch to commit on, with `new` before one to make.
    /// - `Stop:` is where they report back before going on. Questions has what you want to know.
    /// - `[note: …]` shows their note at the step that checks it. Every note this build fixes needs one. Use commas for
    ///   several. Call `ready_to_check` first.
    ///
    /// Small plans can make a round: see `plan`. After a new build, use `change_plan`, or send it again with the same
    /// `Branch:`. End every step with an `[id: …]` of its own: it keeps its answer when its words or notes change.
    /// `[again: what changed]` has it tested again.
    #[tool(annotations(
        title = "Send a test plan",
        read_only_hint = false,
        destructive_hint = false,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    fn send_plan(
        &self,
        Parameters(asked): Parameters<SendPlan>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(self.plan(&asked.project, asked.plan))
    }

    /// Changes single steps of a test plan in Dogear, its title or a text in it, without sending the rest: after a new build,
    /// or to add what else to try. The rest of the plan and the person's answers and notes stay as they are. All the changes
    /// go in, or none do, and then this says which one is wrong and why.
    ///
    /// - `replace` needs the step's `id` and all of its new text in `step`, with its `[note: …]` if it has one. It stays the
    ///   same step and keeps its answer. End it with `[again: what changed]` to have it tested again, in other words each
    ///   time.
    /// - `add` needs the new `step`, with an `[id: …]` of its own, and where it goes: `after` the id of another step, or at
    ///   the end of a `section`, by its name.
    /// - `remove` needs the step's `id`.
    /// - `title` needs the plan's new `title`.
    /// - `text` needs the new `text`, in plain sentences, for under the title, or for under the heading in `section`. It takes
    ///   the place of the sentences that are there.
    /// - `version` needs the app's new `version`.
    /// - `move` needs the step's `id` and the plan it goes `to`, with their answer and notes. It splits a plan they started.
    /// - `round` needs the name of the `round` the plan belongs to, its `order` in it, or both.
    /// - `not_ready` needs a `reason`, like "a fix is being merged". The person sees that instead of the steps, until `ready`.
    /// - `replaced` puts a plan in the person's archive, once newer ones have what's left to test in it. It needs their names
    ///   in `by`. Nothing is deleted, `read_results` still reads it, and they can put it back. Only they can end or delete a
    ///   plan.
    ///
    /// Write a step as in `send_plan`, one in each change, with all its lines. One that starts with `If yes:` or `If no:` goes
    /// after the step whose `Ask:` it's for, in the same section:
    ///
    /// ```markdown
    /// - The lamps come on: `weather rain` [id: lamps] [again: they're brighter now]
    ///   See: Every lamp in the square is lit
    /// ```
    ///
    /// `read_results` gives the ids. For a new section or most of the plan, use `send_plan`. To do `version`, `not_ready` or
    /// `ready` for a whole round, use `change_round`.
    #[tool(annotations(
        title = "Change steps of a test plan",
        read_only_hint = false,
        destructive_hint = false,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    fn change_plan(
        &self,
        Parameters(asked): Parameters<ChangePlan>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(self.changed(&asked))
    }

    /// Changes every plan of a round in Dogear at once, so you don't have to call `change_plan` for each: after a new build,
    /// or when none of them can be tested for a while.
    ///
    /// - `version` is the app's new version.
    /// - `not_ready` marks them as not ready, and says why. The person sees that instead of the steps, until `ready`.
    /// - `new_name` is another name for the round. Each plan keeps its place in it.
    ///
    /// Give one of these or several, and in `except` the names of the plans to leave out. All the others change, or none do,
    /// and then this says which one can't and why. The person's answers, ticks and notes stay as they are, and plans in the
    /// archive aren't touched. It says how many plans it changed, and which ones it left out.
    ///
    /// For anything else, like a step or a plan's place in the round, use `change_plan`.
    #[tool(annotations(
        title = "Change a whole round of test plans",
        read_only_hint = false,
        destructive_hint = false,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    fn change_round(
        &self,
        Parameters(asked): Parameters<ChangeRound>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(self.changed_round(&asked))
    }

    /// Reads how a Dogear test plan went so far: what was done, what was wrong and in which note, what the person
    /// answered, how its commands went with the errors they printed, the pictures they took, and what's left. Then comes the
    /// plan's text, or only the ids of its steps if you ask for it `without_text`. For a plan in a round, it ends with how
    /// far the person is in each plan of the round, and where there are answers you haven't read. The new notes in it are
    /// yours from then on. A step can be wrong with several notes. What the person noted on the way about something else
    /// comes after the steps, also what you've read already.
    ///
    /// What they said before the plan changed is kept too, also about steps that aren't in it any more. The results list
    /// those earlier times with a number, and `earlier` gives one. Look there before you ask them something again.
    ///
    /// When they ask about one step, `step` gives only that one.
    #[tool(annotations(
        title = "Read a test plan's results",
        read_only_hint = false,
        destructive_hint = false,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    fn read_results(
        &self,
        Parameters(asked): Parameters<ReadResults>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(self.results(&asked))
    }
}

impl Server {
    fn plan(&self, project: &str, text: String) -> error::Result<String> {
        let (project, at) = (testing::known(&self.store, project)?, Local::now());
        let words = testing::send(&self.store, &project, &text, at)?;
        self.did(|| Done::plan(project, text, at));
        Ok(words)
    }

    fn changed(&self, asked: &ChangePlan) -> error::Result<String> {
        let project = testing::known(&self.store, &asked.project)?;
        let (words, done) = testing::change(&self.store, &project, &asked.plan, &asked.changes)?;
        self.did(|| done);
        Ok(words)
    }

    fn changed_round(&self, asked: &ChangeRound) -> error::Result<String> {
        let project = testing::known(&self.store, &asked.project)?;
        let (words, done) = rounds::change(&self.store, &project, asked)?;
        // One for each plan, so a Dogear on the PC from before this tool does it too.
        done.into_iter().for_each(|done| self.did(|| done));
        Ok(words)
    }

    fn results(&self, asked: &ReadResults) -> error::Result<String> {
        let project = testing::known(&self.store, &asked.project)?;
        if let Some(number) = asked.earlier {
            return testing::earlier(&self.store, &project, &asked.plan, number);
        }
        if !asked.step.trim().is_empty() {
            let (plan, _) = testing::named(&self.store, &project, &asked.plan)?;
            let words = self.store.one_step(&plan, &asked.step)?;
            return Ok(if self.cloud.is_some() { in_the_cloud(&words) } else { words });
        }
        let (words, told) = testing::results(&self.store, &project, &asked.plan, asked.without_text)?;
        self.did(|| told);
        Ok(if self.cloud.is_some() { in_the_cloud(&words) } else { words })
    }
}
