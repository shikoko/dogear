//! The tools for a project's wiki: an AI writes its pages, changes them and reads them.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::service::RequestContext;
use rmcp::{RoleServer, tool, tool_router};

use super::wiki_inputs::{ChangePage, ListPages, OnePage, SendPages};
use super::{Server, in_words, wiki_words};

#[tool_router(router = wiki_tools, vis = "pub(super)")]
impl Server {
    /// Puts pages in the project's wiki in Dogear: what a quest, a mechanic, a person or a place in the app is and how it
    /// works, with buttons to try it as often as the person likes. A test plan is for one build. A page stays, and nothing on
    /// it can be ticked. Each page is saved by itself: if one has a mistake, this says in which line, and saves the others.
    ///
    /// ```markdown
    /// # The windmill
    /// Page: windmill
    /// Kind: Things to build
    /// Version: 0.5.283
    /// Where: Harbour, Old Street
    /// Changed: Ana buys flour now
    /// Picture: windmill.jpg: Built, with its sails up
    ///
    /// You build it on the hill and grind grain in it overnight.
    ///
    /// ## How it goes
    /// - Find the planks [id: planks]
    ///   There: `go windmill planks`
    ///   See: They lie in a heap you can pick up
    ///
    /// ## What it gives you
    /// Flour. [[ana|Ana]] pays twice as much for it.
    ///
    /// ## Quick actions
    /// - Go to it
    ///   There: `go windmill`
    /// - Start it over
    ///   Sure: What you've built will be gone. Start over?
    ///   Do: `windmill reset`
    ///
    /// ## Leads to
    /// - [[baking]]: flour goes in your own bread
    /// ```
    ///
    /// - Only the title, `Page:` and `Kind:` are needed. `Page:` is the page's own name, and never changes. The same
    ///   name again replaces the page.
    /// - `Kind:` is the heading it's under in the list, so use the same words for the same kind.
    /// - `Where:` has the names of its places as the app gives them in `area`, with commas. Those pages come first there.
    /// - `Changed:` says what's different in the app. In other words than before, it marks the page as changed, and this
    ///   lists the page's test cases. Leave it as it was to mend something quietly. `Picture:` can be there several times.
    /// - "How it goes" has steps as in `send_plan`.
    /// - "Quick actions" has up to 9 buttons. Each does its lines in order: `There:` goes to a place, and `Do:` runs the
    ///   app's own command between backticks. `Sure:` is a yes or no question to ask first, for what can't be undone.
    /// - `[[name]]` or `[[name|words]]` links to a page in any text. It can be one that you haven't written yet.
    /// - "Leads to" has the pages that come after this one. Without it, the page is a dead end.
    /// - All other headings are yours.
    #[tool(annotations(
        title = "Send pages of the wiki",
        read_only_hint = false,
        destructive_hint = false,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    fn send_pages(
        &self,
        Parameters(asked): Parameters<SendPages>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(self.put_pages(&asked))
    }

    /// Changes single things in a page of a project's wiki in Dogear, without sending the rest: its title, kind, version,
    /// place or pictures, what changed, its text, or whole sections by their headings. What you leave out stays as it is. All
    /// of the changes go in, or none do, and then this says what's wrong.
    #[tool(annotations(
        title = "Change a page of the wiki",
        read_only_hint = false,
        destructive_hint = false,
        idempotent_hint = false,
        open_world_hint = false
    ))]
    fn change_page(
        &self,
        Parameters(asked): Parameters<ChangePage>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(self.change_one(&asked))
    }

    /// Lists the pages of a project's wiki in Dogear by their kinds, with each one's name, title, version and how many
    /// notes it has to do and test cases. At the end are the pages without a test case, the links to pages that aren't there yet, and the dead ends: the pages with nothing under "Leads to".
    #[tool(annotations(title = "List the wiki's pages", read_only_hint = true, open_world_hint = false))]
    fn list_pages(
        &self,
        Parameters(asked): Parameters<ListPages>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(wiki_words::list(&self.store, &asked))
    }

    /// Gives the whole text of a page in a project's wiki in Dogear as it was sent, which pages link to it, its notes, its
    /// test cases, and the test plans about it with what was wrong in each.
    #[tool(annotations(title = "Read a page of the wiki", read_only_hint = true, open_world_hint = false))]
    fn read_page(
        &self,
        Parameters(asked): Parameters<OnePage>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(wiki_words::page(&self.store, &asked))
    }

    /// Takes a page out of a project's wiki in Dogear, for something that isn't in the app any more. It goes to an archive, and
    /// nothing is deleted. The person can put it back, and so does sending it again. Only they can delete a page.
    #[tool(annotations(
        title = "Take a page out of the wiki",
        read_only_hint = false,
        destructive_hint = false,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    fn remove_page(
        &self,
        Parameters(asked): Parameters<OnePage>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(self.archive_one(&asked))
    }
}
