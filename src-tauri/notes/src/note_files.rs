//! The files that belong to a note: the names that its words have. Anything can write those, so a name is only used once
//! it's known to stay in the note's folder (fix_files.rs).

use crate::mcp::pictures;
use crate::note::Note;

impl Note {
    /// What an AI can look at: its pictures, its videos, and the end of the app's log.
    pub fn files(&self) -> Vec<&str> {
        let tries = self.still_wrong.iter().flat_map(|again| [&again.fix_video, &again.picture, &again.clip]);
        let mut all = pictures::names(self);
        all.extend([&self.clip, &self.fix_video, &self.log].into_iter().chain(tries).map(String::as_str));
        tidy(all)
    }

    /// The same with the small picture for the list of notes, which only a Dogear needs: yours, the one of somebody you
    /// share with, and the page on an iPhone.
    pub fn files_to_send(&self) -> Vec<&str> {
        let mut all = self.files();
        all.push(&self.thumbnail);
        tidy(all)
    }
}

fn tidy(mut names: Vec<&str>) -> Vec<&str> {
    names.retain(|name| !name.is_empty());
    names.sort_unstable();
    names.dedup();
    names
}
