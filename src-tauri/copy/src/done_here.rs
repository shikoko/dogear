//! What an AI did there that's done here already, until the server knows that too. Its answer can get lost, or something that
//! came later can't be done yet, and then all of it is in the news again. Done twice, a film would have each version twice.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use dogear_notes::done::stand_in;
use dogear_notes::error::Error;
use dogear_notes::store::write_whole;

use crate::Result;
use crate::server::Did;

/// In Dogear's folder.
const FILE: &str = ".done-from-the-cloud.json";

pub(crate) struct DoneHere {
    file: PathBuf,
    /// By its number there, with a stand-in for what it was: another server begins at 1 again.
    all: BTreeMap<u64, String>,
}

impl DoneHere {
    /// What the server knows about isn't in the news any more, and doesn't have to be remembered.
    pub fn load(root: &Path, news: &[Did]) -> Result<Self> {
        let file = root.join(FILE);
        if news.is_empty() {
            if file.exists() {
                fs::remove_file(&file)?;
            }
            return Ok(Self { file, all: BTreeMap::new() });
        }
        let text = fs::read_to_string(&file).unwrap_or_default();
        let mut all: BTreeMap<_, _> = serde_json::from_str(&text).unwrap_or_default();
        all.retain(|number, what| news.iter().any(|did| did.number == *number && stand_in_for(did) == *what));
        Ok(Self { file, all })
    }

    pub fn has(&self, did: &Did) -> bool {
        self.all.contains_key(&did.number)
    }

    pub fn add(&mut self, did: &Did) -> Result<()> {
        self.all.insert(did.number, stand_in_for(did));
        Ok(write_whole(&self.file, &serde_json::to_vec(&self.all).map_err(Error::from)?)?)
    }
}

fn stand_in_for(did: &Did) -> String {
    stand_in([did.did.to_string().as_str()])
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn its_remembered_until_the_server_knows() {
        let root = tempfile::tempdir().unwrap();
        let did = |number, note: &str| Did { number, did: json!({ "did": "read", "note": note }) };
        let news = [did(1, "door"), did(2, "lamp")];
        let mut here = DoneHere::load(root.path(), &news).unwrap();
        assert!(!here.has(&news[0]));
        here.add(&news[0]).unwrap();
        let again = DoneHere::load(root.path(), &news).unwrap();
        assert!(again.has(&news[0]) && !again.has(&news[1]));
        // Another server has other things with the same numbers.
        assert!(!DoneHere::load(root.path(), &[did(1, "gate")]).unwrap().has(&did(1, "gate")));
        DoneHere::load(root.path(), &[]).unwrap();
        assert!(!root.path().join(FILE).exists());
    }
}
