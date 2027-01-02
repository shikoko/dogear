//! A test run, for an AI: it reads what happened at each step, and sees moments of the films. It can't start one: only the
//! person does.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::service::RequestContext;
use rmcp::{RoleServer, tool, tool_router};

use super::inputs::ReadRun;
use super::plan_pictures::{Asked, names_in};
use super::{Server, in_words, testing, waits};
use crate::error::{self, Error};
use crate::plans::ListedPlan;
use crate::test_run_words as words;

const NO_RUN: &str = "There's no test run yet. Only the person can start one, with \"Run without you\" on the page of the test cases: Dogear \
                      then does the steps that have commands or places by itself, and films each.";

#[tool_router(router = run_tools, vis = "pub(super)")]
impl Server {
    /// Reads the last test run of a test plan. In a run, Dogear does the steps that have commands or places by itself in
    /// the running app, and films each one: the person starts it, and you can't. This gives what each command was answered,
    /// what `Write down:` kept, how long a `Wait until:` took, the errors that the app wrote in its log, the path of each film,
    /// and at which step the app closed or stopped answering. If the app tells Dogear its frame rate, each step has the
    /// average and the slowest second. It also says which commands were left out, as the app doesn't run them for Dogear. The person can run only
    /// one step too, and then the others are from an earlier run. A run never says that something passed. The person decides
    /// that from the films.
    ///
    /// With `step` it gives only that step, with pictures from its film in order. Look at those to see what happened.
    /// `wait_for_person` tells you when a run has ended.
    #[tool(annotations(title = "Read a test run", read_only_hint = true, open_world_hint = false))]
    fn read_run(
        &self,
        Parameters(asked): Parameters<ReadRun>,
        from: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, String> {
        self.was_asked(&from);
        in_words(self.run(&asked)).map(CallToolResult::success)
    }
}

impl Server {
    fn run(&self, asked: &ReadRun) -> error::Result<Vec<ContentBlock>> {
        let project = testing::known(&self.store, &asked.project)?;
        let plan = self.plan_with_a_run(&project, &asked.plan)?;
        let run = plan.run.as_ref().ok_or_else(|| Error::said(NO_RUN))?;
        // It gets the run whether this works or not.
        let _ = waits::has_read_run(&self.store, &plan);
        let Some(number) = asked.step else {
            return Ok(vec![ContentBlock::text(words::whole(&plan, run, &self.store.who(&project)))]);
        };
        let ran = number.checked_sub(1).and_then(|at| run.steps.get(at)).ok_or_else(|| {
            let count = run.steps.len();
            Error::said(format!("The run has no step {number}. It did {count}, and the first is 1."))
        })?;
        let mut shown = vec![ContentBlock::text(words::step(&plan, run, number, ran))];
        if ran.moments.is_empty() {
            return Ok(shown);
        }
        let folder = run.folder.strip_prefix(self.store.root()).ok().and_then(names_in).unwrap_or_default().join("/");
        match self.see(&Asked { folder, names: ran.moments.clone(), more: 0 }) {
            Ok(pictures) => shown.extend(pictures),
            // The films of an old run aren't in the cloud copy any more, or not yet. The words are.
            Err(problem) => shown.push(ContentBlock::text(format!("Its pictures can't be shown. {problem}"))),
        }
        Ok(shown)
    }

    /// The plan with this name, or the one that had a run last.
    fn plan_with_a_run(&self, project: &str, name: &str) -> error::Result<ListedPlan> {
        if !name.trim().is_empty() {
            return Ok(testing::named(&self.store, project, name)?.0);
        }
        let plans = self.store.plans().into_iter().filter(|plan| plan.project == project && plan.run.is_some());
        let at = |plan: &ListedPlan| plan.run.as_ref().and_then(|run| run.began());
        plans.max_by_key(at).ok_or_else(|| Error::said(NO_RUN))
    }
}
