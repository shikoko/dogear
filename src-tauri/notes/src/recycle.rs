//! Deleting something, so that it can be brought back.

use std::path::Path;
#[cfg(not(target_family = "wasm"))]
use std::time::{Duration, Instant};

use crate::error::Result;
#[cfg(not(target_family = "wasm"))]
use crate::store::{Store, is_plain};

/// To the Recycle Bin. Windows doesn't move a folder while a file in it is open. Something reads all the files after each
/// change, but never for long, so it's tried again for a while.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn bin(path: &Path) -> Result<()> {
    let patience = Duration::from_secs(if cfg!(windows) { 2 } else { 0 });
    until_it_goes(
        patience,
        || path.exists(),
        || {
            trash::delete(path).map_err(|problem| {
                crate::error::Error::said(format!("It couldn't be moved to the Recycle Bin: {problem}"))
            })
        },
    )
}

#[cfg(not(target_family = "wasm"))]
fn until_it_goes(patience: Duration, is_there: impl Fn() -> bool, bin: impl Fn() -> Result<()>) -> Result<()> {
    let begun = Instant::now();
    loop {
        match bin() {
            Err(_) if begun.elapsed() < patience && is_there() => std::thread::sleep(Duration::from_millis(50)),
            result => return result,
        }
    }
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

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::error::Error;

    #[test]
    fn a_folder_with_an_open_file_goes_once_the_file_is_closed() {
        let try_it = |patience: u64, is_there: bool, works_at: u32| {
            let tried = Cell::new(0);
            let bin = || {
                tried.set(tried.get() + 1);
                if tried.get() < works_at { Err(Error::said("It's in use")) } else { Ok(()) }
            };
            (until_it_goes(Duration::from_millis(patience), || is_there, bin).is_ok(), tried.get())
        };
        assert_eq!(try_it(2000, true, 3), (true, 3));
        assert_eq!(try_it(2000, false, 3), (false, 1), "it's gone some other way");
        assert_eq!(try_it(0, true, 3), (false, 1));
        assert!(!try_it(60, true, u32::MAX).0);
    }
}
