//! The iPhones that are let in to a cloud copy (cloud/src/phones.ts): what Dogear's page about them shows, and does.

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::Result;
use crate::server::Server;

/// Whose iPhone it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Whose {
    pub number: u32,
    /// Empty for the one whose cloud copy it is, if they've never shared a project.
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Phone {
    pub number: u32,
    pub person: Whose,
    /// When it was let in, and when it was there last, in milliseconds.
    pub made: i64,
    pub last: i64,
    /// It asks for Face ID.
    pub locks: bool,
    /// The names of the projects that it sees. None if it sees all of them.
    pub sees: Option<Vec<String>>,
}

/// A code that nobody has used yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waits {
    pub until: i64,
    /// An iPhone's camera has read it.
    pub scanned: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Phones {
    pub phones: Vec<Phone>,
    pub waits: Option<Waits>,
}

/// What lets one iPhone in. Only this once is it known.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneCode {
    /// What's in the picture that the iPhone scans.
    pub link: String,
    pub letters: String,
    pub until: i64,
}

impl Server {
    /// The ones of whoever asks. The owner of the cloud copy sees everyone's.
    pub fn phones(&self) -> Result<Phones> {
        self.ask_at("shared/phones", &json!({}))
    }

    /// The one before it doesn't work any more.
    pub fn phone_code(&self) -> Result<PhoneCode> {
        self.ask_at("shared/phone-code", &json!({}))
    }

    /// The code doesn't work any more.
    pub fn hide_phone_code(&self) -> Result<()> {
        self.done("phone-hide", &json!({}))
    }

    /// Takes one out. It's told nothing any more, from then on.
    pub fn remove_phone(&self, phone: u32) -> Result<()> {
        self.done("phone-out", &json!({ "phone": phone }))
    }
}
