//! What the tools for a project's test cases take. The words here are what an AI reads about it, so they say all it needs.

use rmcp::schemars;
use serde::Deserialize;

use crate::case_results::State;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct SendCases {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// Any number of them, each as a whole.
    pub cases: Vec<NewCase>,
    /// Types to add to the project's own, only for what none of them covers.
    #[serde(default)]
    pub new_types: Vec<String>,
    /// Parts to add to the project's own, only for what none of them covers.
    #[serde(default)]
    pub new_parts: Vec<String>,
}

/// One test case.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars", inline)]
pub struct NewCase {
    /// Its title, the lines about it and its steps, in Markdown, as this tool's description says. With `from_plan`, leave the
    /// steps out.
    pub text: String,
    /// To make it of steps that are in a test plan already: the plan's name, as `send_plan` gave it. They come along as
    /// they're written there. What the person answered at them is the first time in the test case's history.
    #[serde(default)]
    pub from_plan: String,
    /// With `from_plan`: each step's own `[id: …]`, or its words if it has none. Leave it out for all of the plan's steps.
    #[serde(default)]
    pub steps: Vec<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct LabelCases {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// All the test cases to label, once each.
    pub cases: Vec<LabelCase>,
    /// Types to add to the project's own, only for what none of them covers.
    #[serde(default)]
    pub new_types: Vec<String>,
    /// Parts to add to the project's own, only for what none of them covers.
    #[serde(default)]
    pub new_parts: Vec<String>,
}

/// One test case, and what's different in its labels. What you leave out stays as it is.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars", inline)]
pub struct LabelCase {
    /// Its own name, as its `Case:` line has it.
    pub case: String,
    #[serde(default, rename = "type")]
    pub sort: Option<String>,
    /// The part of the app, as the notes have it.
    #[serde(default)]
    pub part: Option<String>,
    /// The person or place it's about. Empty for none.
    #[serde(default)]
    pub about: Option<String>,
    /// All the pages of the wiki that it belongs to, by their names.
    #[serde(default)]
    pub pages: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct TestAgain {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// The test cases' own names, as `list_cases` gives them.
    pub cases: Vec<String>,
    /// What changed in the app that they cover, in a few words that the person understands, like "The baker has new prices".
    /// Leave it empty to take the mark away again.
    #[serde(default)]
    pub why: String,
}

/// Where a test case stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars", inline)]
pub enum Stands {
    NeverTested,
    Passed,
    Failed,
    TestAgain,
}

impl Stands {
    pub fn is(self, state: State) -> bool {
        let its = match state {
            State::Never => Self::NeverTested,
            State::Passed => Self::Passed,
            State::Failed => Self::Failed,
            State::Again => Self::TestAgain,
        };
        self == its
    }
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct ListCases {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// Only test cases of this type.
    #[serde(default, rename = "type")]
    pub sort: Option<String>,
    /// Only ones about this part of the app.
    #[serde(default)]
    pub part: Option<String>,
    /// Only ones about this person or place.
    #[serde(default)]
    pub about: Option<String>,
    /// Only ones that belong to this page of the wiki, by its name.
    #[serde(default)]
    pub page: Option<String>,
    /// Only ones that stand like this.
    #[serde(default)]
    pub state: Option<Stands>,
    /// Only ones that were last fine in this version of the app.
    #[serde(default)]
    pub worked_in: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct OneCase {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// The test case's own name, as its `Case:` line has it.
    pub case: String,
}
