//! What a test run keeps of each step: its film, pictures from it for an AI, and what the app wrote in its log meanwhile.

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::clip;
use crate::error::Result;
use crate::ring::ClipFrame;
use crate::test_run::{RanStep, keep_printed};
use crate::told;

/// The longest film. Of a step that takes longer, it's the end. It's all in memory until the step is over.
pub const LONGEST: Duration = Duration::from_secs(45);
/// A film of each step is a lot, so they're smaller than the clip of a note.
const BITRATE: u32 = 4_000_000;
/// The most of the log that's read after one step.
const MOST_LOG: u64 = 8 * 1024 * 1024;

/// Where the app's log ended when the step began.
pub struct Log {
    file: PathBuf,
    from: u64,
}

impl Log {
    /// None if the app doesn't say where it is.
    pub fn of(live: &Path, pid: u32) -> Option<Self> {
        let file = told::log_of(live, pid)?;
        let from = fs::metadata(&file).ok()?.len();
        Some(Self { file, from })
    }

    /// What's in it since.
    fn since(&self) -> std::io::Result<Vec<u8>> {
        let mut file = File::open(&self.file)?;
        // An app that started a new one meanwhile has all of it since.
        let from = if file.metadata()?.len() < self.from { 0 } else { self.from };
        file.seek(SeekFrom::Start(from))?;
        let mut log = Vec::new();
        file.take(MOST_LOG).read_to_end(&mut log)?;
        Ok(log)
    }
}

/// Keeps all of it in the run's folder, under `name`. A part that can't be kept doesn't take the others with it.
pub fn keep(folder: &Path, name: &str, clip: (Vec<ClipFrame>, Duration), log: Option<&Log>, ran: &mut RanStep) {
    if let Err(problem) = film(folder, name, clip, ran) {
        ran.unfilmed = problem.to_string();
    }
    if let Some(log) = log.and_then(|log| log.since().ok()) {
        let _ = keep_printed(folder, &format!("{name}.txt"), &log, ran);
    }
}

fn film(folder: &Path, name: &str, (frames, length): (Vec<ClipFrame>, Duration), ran: &mut RanStep) -> Result<()> {
    let moments = clip::pictures(&frames, length, Duration::ZERO);
    for (number, (_, jpeg)) in (1..).zip(moments) {
        let moment = format!("{name}-{number}.jpg");
        fs::write(folder.join(&moment), jpeg)?;
        ran.moments.push(moment);
    }
    if let Some(last) = frames.last() {
        ran.picture = format!("{name}.jpg");
        fs::write(folder.join(&ran.picture), &last.jpeg)?;
    }
    let film = format!("{name}.mp4");
    if let Err(problem) = clip::write(&frames, length, &folder.join(&film), BITRATE) {
        // Half a video doesn't play.
        let _ = fs::remove_file(folder.join(&film));
        return Err(problem);
    }
    (ran.film, ran.seconds) = (film, length.as_secs_f64());
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::sync::Arc;

    use super::*;

    #[test]
    fn only_what_the_app_wrote_since_is_kept() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("game.log");
        fs::write(&file, "An error from before\n").unwrap();
        let log = Log { file: file.clone(), from: fs::metadata(&file).unwrap().len() };
        File::options().append(true).open(&file).unwrap().write_all(b"Rain on\nError: no cloud\n").unwrap();
        let mut ran = RanStep::default();
        keep(folder.path(), "1", (Vec::new(), Duration::ZERO), Some(&log), &mut ran);
        assert_eq!((ran.printed.as_str(), ran.lines, ran.wrong), ("1.txt", 2, 1));
        assert!(ran.film.is_empty() && !ran.unfilmed.is_empty());
        // The app started a new one.
        fs::write(&file, "New\n").unwrap();
        assert_eq!(log.since().unwrap(), b"New\n");
    }

    #[test]
    fn pictures_are_kept_even_if_the_film_cant_be() {
        let folder = tempfile::tempdir().unwrap();
        let frame = |ms, jpeg: &[u8]| ClipFrame { offset: Duration::from_millis(ms), jpeg: Arc::from(jpeg) };
        let mut ran = RanStep::default();
        let clip = (vec![frame(0, b"not a"), frame(900, b"picture")], Duration::from_secs(1));
        keep(folder.path(), "2", clip, None, &mut ran);
        assert_eq!((ran.picture.as_str(), ran.moments.len(), ran.film.as_str()), ("2.jpg", 2, ""));
        assert!(!folder.path().join("2.mp4").exists());
    }
}
