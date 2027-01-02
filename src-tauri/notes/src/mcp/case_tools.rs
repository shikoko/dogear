//! The tools for a project's test cases: an AI writes them, labels them, says which have to be tested again, and reads how
//! they went. Only the person tests them.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::service::RequestContext;
use rmcp::{RoleServer, tool, tool_router};

use super::case_inputs::{LabelCases, ListCases, OneCase, SendCases, TestAgain};
use super::{Server, case_words, in_words};

#[tool_router(router = case_tools, vis = "pub(super)")]
impl Server {
    /// Puts test cases in the project in Dogear: what has to work in every version of the app, so that the person finds out
    /// when something that used to work breaks. A test plan is for what you've just built. A test case stays for good and is
    /// never used up. They test some of them whenever they like, and Dogear keeps how each one went every time: the version,
    /// the date, and their notes. Each is saved by itself: if one has a mistake, this says in which line, and saves the others.
    ///
    /// ```markdown
    /// # Buy a loaf from the baker
    /// Case: buy-a-loaf
    /// Type: Quest
    /// Part: Shops
    /// About: Ana
    /// Page: bakery, ana
    ///
    /// She only sells it in the morning.
    ///
    /// - Go to the bakery [id: there]
    ///   There: `go bakery`
    /// - Buy a loaf [id: buy]
    ///   Do: Make it morning: `day 09:00`
    ///   See: Ana wraps it and says what it costs
    ///   Check: `bag count bread`: 1
    /// ```
    ///
    /// - `Case:` is its own name, and never changes. The same name again replaces it, and its history stays.
    /// - `Type:` is what kind of thing it tests, in the project's own words, like Quest, Interaction, Look or Movement. `Part:`
    ///   is the part of the app, as the notes have it. `list_cases` gives both. Add one only if none fits.
    /// - `About:` is the person or place it's about. Leave it out if there's none.
    /// - `Page:` has the pages of the wiki that say how it should work. It's needed once the project has a wiki.
    /// - The steps are as in `send_plan`, without `Stop:`, questions, notes or git. Start from nothing: say how to get there
    ///   and how to set things up, so that it can be done in any version, by itself, and any number of times.
    /// - Where the app can say it itself, add a `Check:`: a command that only asks, and the answer it should give, also `at least
    ///   3`, `at most 5` or `one of rain, snow`. They see right or wrong, and still decide whether it passed.
    /// - Prefer `Wait until:` to `Wait:`, so that a run without them goes on once the app is ready. What `send_plan` says about
    ///   it, `Write down:`, `Repeat:` and `Sure:` counts here too.
    /// - One test case is one thing that works or doesn't. Several short ones say more than a long one.
    #[tool(annotations(
        title = "Send test cases",
        read_only_hint = false,
        destructive_hint = false,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    fn send_cases(
        &self,
        Parameters(asked): Parameters<SendCases>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(self.put_cases(&asked))
    }

    /// Changes the labels of test cases in Dogear: their type, the part of the app, the person or place, and the pages of the
    /// wiki. The person filters and sorts by them. Labels that they chose themselves stay as they are.
    #[tool(annotations(
        title = "Label test cases",
        read_only_hint = false,
        destructive_hint = false,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    fn label_cases(
        &self,
        Parameters(asked): Parameters<LabelCases>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(self.label_all(&asked))
    }

    /// Marks test cases in Dogear that have to be tested again, because you changed something that they cover. The person sees
    /// them as "test again", with your reason. Do it whenever a change can have broken what worked, and only for the ones that
    /// it touches. New words in a text, or a test case that you only wrote better, need no mark. It goes by itself once
    /// they've tested it.
    #[tool(annotations(
        title = "Mark test cases to test again",
        read_only_hint = false,
        destructive_hint = false,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    fn test_again(
        &self,
        Parameters(asked): Parameters<TestAgain>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(self.mark_to_test_again(&asked))
    }

    /// Lists a project's test cases in Dogear by their types, each with its labels, where it stands, and the version it last
    /// worked in. It also gives the types and parts there are, and the pages of the wiki that have no test case yet.
    #[tool(annotations(title = "List test cases", read_only_hint = true, open_world_hint = false))]
    fn list_cases(
        &self,
        Parameters(asked): Parameters<ListCases>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(case_words::list(&self.store, &asked))
    }

    /// Gives the whole text of a test case in Dogear, and its history: every time it was tested, with the version, the date,
    /// what was wrong and the person's notes.
    #[tool(annotations(title = "Read a test case", read_only_hint = true, open_world_hint = false))]
    fn read_case(
        &self,
        Parameters(asked): Parameters<OneCase>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(case_words::case(&self.store, &asked))
    }

    /// Takes a test case out of use in Dogear, for something that isn't in the app any more. It goes to an archive with its
    /// history, and nothing is deleted. The person can put it back, and so does sending it again. Only they can delete one.
    #[tool(annotations(
        title = "Take a test case out of use",
        read_only_hint = false,
        destructive_hint = false,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    fn remove_case(
        &self,
        Parameters(asked): Parameters<OneCase>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(self.archive_a_case(&asked))
    }
}
