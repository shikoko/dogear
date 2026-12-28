//! A copy of a file an AI made, that's only there under its own name once it's whole. If it isn't kept, it's deleted.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

pub struct Draft {
    draft: PathBuf,
    kept: bool,
}

impl Draft {
    /// `name` only tells it from another one that's being made.
    pub fn copy(from: &Path, folder: &Path, name: &str) -> Result<Self> {
        // Not a name that begins with "fix": the notebook would take it for the video.
        let draft = folder.join(format!("after-{}-{name}.tmp", program()));
        let this = Self { draft, kept: false };
        copy(from, &this.draft)?;
        Ok(this)
    }

    pub fn path(&self) -> &Path {
        &self.draft
    }

    /// Gives the name back.
    pub fn keep(mut self, folder: &Path, name: &str) -> Result<String> {
        fs::rename(&self.draft, folder.join(name))
            .map_err(|problem| Error::said(format!("{name} couldn't be saved. Is it open somewhere? ({problem})")))?;
        self.kept = true;
        Ok(name.into())
    }
}

/// Two programs can be at the same thing.
#[cfg(not(target_family = "wasm"))]
fn program() -> u32 {
    std::process::id()
}

#[cfg(not(target_family = "wasm"))]
fn copy(from: &Path, to: &Path) -> Result<()> {
    fs::copy(from, to)?;
    Ok(())
}

/// In the cloud copy there's only this one.
#[cfg(target_family = "wasm")]
fn program() -> u32 {
    0
}

/// There the file is in memory, and there's no room for it twice.
#[cfg(target_family = "wasm")]
fn copy(from: &Path, to: &Path) -> Result<()> {
    fs::hard_link(from, to)?;
    Ok(())
}

impl Drop for Draft {
    fn drop(&mut self) {
        if !self.kept {
            let _ = fs::remove_file(&self.draft);
        }
    }
}
