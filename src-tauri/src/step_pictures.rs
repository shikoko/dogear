//! Taking a picture for a step of a test plan, without making a note. Unreal's editor draws only a few frames a second while
//! another window has the keyboard, and what the game says about itself would then be wrong in the picture. So the app gets
//! the keyboard for a moment first.

use std::thread;
use std::time::Duration;

use chrono::Local;
use fast_image_resize::Resizer;
use image::codecs::png::PngEncoder;
use image::{ExtendedColorType, ImageEncoder};
use serde::Deserialize;
use tauri::{AppHandle, State, WebviewWindow};

use crate::capture::{self, small_jpeg};
use crate::error::{Error, Result};
use crate::marks::Still;
use crate::plan_pictures::Shot;
use crate::settings::Settings;
use crate::state::Dogear;
use crate::target::{self, Target};
use crate::turns::lock;
use crate::{plan_lock, plan_page, windows};

/// How long the app has the keyboard before the picture. What it shows about its speed is often of the last second.
const SETTLES: Duration = Duration::from_millis(1500);

const PAUSED: &str = "Recording is paused, so Dogear can't take a picture.";
const NOT_LISTED: &str = "This app isn't on Dogear's list, so it can't take a picture of it.";

/// What you did last at the step, as the page knows it (`Shot`).
#[derive(Deserialize)]
pub struct After {
    number: usize,
    did: String,
    words: String,
}

/// Takes a picture of the app you're testing, and keeps it at the step.
#[tauri::command(async)]
pub fn take_picture(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    window: WebviewWindow,
    project: String,
    name: String,
    key: String,
    after: After,
) -> Result<()> {
    let settings = dogear.settings();
    if settings.paused {
        return Err(Error::said(PAUSED));
    }
    let from = if window.label() == windows::NOTE {
        under(&dogear)?
    } else {
        open(&dogear, &settings, &project).ok_or_else(|| {
            Error::said(format!("Open {} first, so that Dogear can take a picture of it.", settings.name_of(&project)))
        })?
    };
    plan_lock::hold(&app, &dogear, &project, &name)?;
    let still = in_front(&window, from.hwnd)?;
    let mut png = Vec::new();
    PngEncoder::new(&mut png).write_image(&still.rgba, still.width, still.height, ExtendedColorType::Rgba8)?;
    let small = small_jpeg(&mut Resizer::new(), &still.rgba, still.width, still.height).ok();
    let shot = Shot { step: key, after: after.number, did: after.did, words: after.words, ..Shot::default() };
    dogear.store.add_picture(&project, &name, shot, (&png, small.as_deref()), Local::now())?;
    plan_page::changed(&app)
}

#[tauri::command(async)]
pub fn delete_picture(
    app: AppHandle,
    dogear: State<'_, Dogear>,
    project: String,
    name: String,
    picture: String,
) -> Result<()> {
    plan_lock::hold(&app, &dogear, &project, &name)?;
    dogear.store.delete_picture(&project, &name, &picture)?;
    plan_page::changed(&app)
}

/// The app that the small box is over. Nothing is taken of one that you haven't added.
fn under(dogear: &Dogear) -> Result<Target> {
    let pending = lock(&dogear.pending);
    let pending = pending.as_ref().ok_or_else(|| Error::said("The step has closed."))?;
    if pending.project.is_some() { Ok(pending.target.clone()) } else { Err(Error::said(NOT_LISTED)) }
}

/// The window of the project's app: the one that's recorded, or else the largest one that's open.
fn open(dogear: &Dogear, settings: &Settings, project: &str) -> Option<Target> {
    let is_its = |window: &Target| settings.project(&window.exe) == Some(project);
    let recorded = dogear.recording().window.filter(|window| is_its(window) && target::there(window));
    recorded.or_else(|| {
        let found = target::open_apps().into_iter().find(is_its)?;
        let hwnd = target::window_of(found.pid, "").unwrap_or(found.hwnd);
        Some(Target { hwnd, ..found })
    })
}

/// A picture of the app's window while that's in front. The keyboard then comes back to the window of Dogear that asked,
/// unless you've gone somewhere else meanwhile.
fn in_front(asked: &WebviewWindow, hwnd: isize) -> Result<Still> {
    let is_in_front = || target::front().is_some_and(|front| front.hwnd == hwnd);
    if is_in_front() {
        return capture::still(hwnd);
    }
    target::bring_up(hwnd);
    thread::sleep(SETTLES);
    let still = capture::still(hwnd);
    if is_in_front() && asked.is_visible().unwrap_or(false) {
        windows::give_keys(asked);
    }
    still
}
