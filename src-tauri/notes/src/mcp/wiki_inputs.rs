//! What the tools for a wiki's pages take. The words here are what an AI reads about it, so they say all it needs.

use rmcp::schemars;
use serde::Deserialize;

use crate::wiki_change::PageChange;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct SendPages {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// Each page as a whole, in Markdown, as this tool's description says. Any number of them.
    ///
    /// A picture is the full path of a PNG, JPEG or WebP, and Dogear copies it. One that the page has already goes by its name
    /// there, as `read_page` gives it. It stays for as long as the page has it.
    ///
    /// Write for the person who plays or uses the app and wants to know how it works: plain words, and nothing about its
    /// code. Take what's true from the app itself, for the version you name.
    ///
    /// They never see a command that goes somewhere, only a button. So write each place on a `There:` line of its own, as
    /// ``There: `go 120 40 8` `` or ``There: `go baker` ``, and never say how to press anything in Dogear.
    pub pages: Vec<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct ChangePage {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// The page's own name, as its `Page:` line has it. That never changes.
    pub page: String,
    #[serde(flatten)]
    pub change: PageChange,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct ListPages {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// Only pages of this kind, as their `Kind:` lines have it.
    #[serde(default)]
    pub kind: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct OnePage {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// The page's own name, as its `Page:` line has it.
    pub page: String,
}
