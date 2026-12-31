//! What's kept of an app when you press a shortcut over it: its picture, its last seconds, and what it says about itself.

use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

use crate::capture::{self, AFTER, Recorded};
use crate::pending::{PAUSED, Pending, cut_short};
use crate::ring::ClipFrame;
use crate::save::Kept;
use crate::settings::Settings;
use crate::state::Dogear;
use crate::told::{self, Told};
use crate::turns::lock;

/// The picture for a note about the step, unless you've gone on to a note already, which took its own.
pub fn late_still(app: &AppHandle, hwnd: isize, number: i64) {
    let still = capture::still(hwnd);
    let dogear = app.state::<Dogear>();
    if let Some(pending) = lock(&dogear.pending).as_mut().filter(|it| it.number == number && it.still_to_come) {
        pending.still_to_come = false;
        pending.has_still(still);
    }
}

/// Keeps how the app is now: its picture, its last seconds, and what it says about itself.
pub fn keep(app: &AppHandle, dogear: &Dogear, pending: &mut Pending, settings: &Settings, now: Instant) {
    if keep_all_but_still(app, dogear, pending, settings, now) {
        pending.take_still();
    }
}

/// The same without its picture. False if there can't be one, as recording is paused.
pub fn keep_all_but_still(
    app: &AppHandle,
    dogear: &Dogear,
    pending: &mut Pending,
    settings: &Settings,
    now: Instant,
) -> bool {
    (pending.kept, pending.whole, pending.told) = (Kept::default(), None, Told::default());
    (pending.no_clip, pending.problem) = (String::new(), String::new());
    if settings.paused {
        pending.problem = PAUSED.into();
        return false;
    }
    let (hwnd, pid) = (pending.target.hwnd, pending.target.pid);
    let told = thread::spawn(move || told::live_folder().map(|live| told::by(&live, pid)));
    let wanted = Duration::from_secs(settings.seconds);
    let recorded = dogear.recorder.recorded(hwnd);
    if let Some(recorded) = &recorded {
        (pending.kept.frames, pending.kept.length) = recorded.clip(now, wanted);
    }
    pending.whole = Some(whole(app.clone(), hwnd, recorded, now, wanted));
    let recorded = if pending.kept.frames.is_empty() { Duration::ZERO } else { pending.kept.length };
    pending.no_clip = cut_short(recorded, wanted);
    pending.told = told.join().ok().flatten().unwrap_or_default();
    true
}

/// The clip with the seconds after the shortcut too. What happens next is often the point, and
/// the app goes on being recorded while you type.
fn whole(
    app: AppHandle,
    hwnd: isize,
    recorded: Option<Recorded>,
    pressed: Instant,
    before: Duration,
) -> JoinHandle<(Vec<ClipFrame>, Duration)> {
    thread::spawn(move || {
        let end = pressed + AFTER;
        thread::sleep(end.saturating_duration_since(Instant::now()));
        // The recording may only have started after the shortcut.
        let recorded = recorded.or_else(|| app.state::<Dogear>().recorder.recorded(hwnd));
        recorded.map(|recorded| recorded.clip(end, before + AFTER)).unwrap_or_default()
    })
}
