//! Deleting something, so that it can be brought back.

use std::path::Path;

use crate::error::Result;
#[cfg(not(target_family = "wasm"))]
use crate::store::{Store, is_plain};

/// To the Recycle Bin.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn bin(path: &Path) -> Result<()> {
    trash::delete(path)
        .map_err(|problem| crate::error::Error::said(format!("It couldn't be moved to the Recycle Bin: {problem}")))
}

/// On a server there's none, and what's there is a copy.
#[cfg(target_family = "wasm")]
pub(crate) fn bin(path: &Path) -> Result<()> {
    if path.is_dir() {
        std::fs::remove_dir_all(path)?
    } else {
        std::fs::remove_file(path)?
    }
    Ok(())
}

#[cfg(not(target_family = "wasm"))]
impl Store {
    /// Everything of a project, for one that this PC isn't in any more. It may never have come.
    pub fn bin_project(&self, project: &str) -> Result<()> {
        let folder = self.root().join(project);
        let _turn = self.turn();
        if is_plain(project) && folder.is_dir() { bin(&folder) } else { Ok(()) }
    }
}
