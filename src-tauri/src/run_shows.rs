//! Where you see how a test run goes, and that it's over. Started from the small box over the app, it's in that box. Started
//! from the notebook, it's in the line over the app, and in the notebook at the end. None of them takes the keyboard from the
//! app before it's over, and they're windows of their own, so they aren't in the films.

use std::thread;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter};

use crate::note_box::{self, OPENED, Wanted};
use crate::{strip, target, windows};

const LOOK_EVERY: Duration = Duration::from_millis(50);
/// How long the notebook can take to come to the front.
const SHOWS_ITSELF_IN: Duration = Duration::from_secs(1);

pub struct Shows {
    pub app: AppHandle,
    /// The one that the run is in.
    pub pid: u32,
    /// You started it from the small box.
    pub in_box: bool,
}

impl Shows {
    /// The box is there, and reads again how the run goes.
    fn in_the_box(&self) -> bool {
        let shows = self.in_box && windows::note_showing(&self.app);
        if shows {
            let _ = self.app.emit_to(windows::NOTE, OPENED, ());
        }
        shows
    }

    pub fn step(&self, at: (usize, usize), title: &str) {
        // What was kept for a note is from before the run.
        note_box::went_on(&self.app);
        if !self.in_the_box() {
            strip::run_is_at(&self.app, at, title);
        }
    }

    pub fn story_comes_back(&self) {
        if !self.in_the_box() {
            strip::story_comes_back(&self.app);
        }
    }

    /// `cut` if it didn't get to the last of its steps.
    pub fn is_over(&self, steps: usize, cut: bool) {
        if !self.goes_there() {
            strip::run_is_over(&self.app, steps, cut);
        }
    }

    /// Goes to where you see that it's over, if you left the app alone or you're looking at Dogear. Anywhere else, what you're
    /// doing stays in front. False if you don't see it then.
    fn goes_there(&self) -> bool {
        let front = target::front();
        let is_app = front.as_ref().is_some_and(|front| front.pid == self.pid);
        if self.in_box && is_app {
            strip::close(&self.app);
            // As if you'd pressed the shortcut: it has the keyboard then.
            note_box::press(&self.app, Wanted::Plan);
            return true;
        }
        if self.in_the_box() {
            return true;
        }
        if front.is_some_and(|front| !is_app && front.pid != std::process::id()) {
            return false;
        }
        windows::show_notebook(&self.app);
        // Windows doesn't always let it come to the front, and then you're still in the app.
        let asked = Instant::now();
        while !windows::notebook_in_front(&self.app) {
            if asked.elapsed() > SHOWS_ITSELF_IN {
                return false;
            }
            thread::sleep(LOOK_EVERY);
        }
        strip::close(&self.app);
        true
    }
}
