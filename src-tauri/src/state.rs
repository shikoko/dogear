//! What the running app holds on to.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use tauri::{AppHandle, Emitter};

use crate::capture::Recorder;
use crate::cloud::Cloud;
use crate::error::Result;
use crate::invitation::Invitation;
use crate::marks::Still;
use crate::note_box::Wanted;
use crate::pending::Pending;
use crate::place::Place;
use crate::run_alone::Alone;
use crate::run_live::Lives;
use crate::run_now::Now;
use crate::running::Running;
use crate::saving::Saving;
use crate::settings::{self, Settings};
use crate::speech::Speech;
use crate::speech_page::Getting;
use crate::step_box::Ready;
use crate::store::Store;
use crate::story::Stories;
use crate::strip::Strip;
use crate::target::Target;
use crate::turns::lock;
use crate::updates::Updates;
use crate::wiki_box::OnWiki;

/// Sent to the windows when the settings, or what's being recorded, changed.
pub const CHANGED: &str = "changed";

/// What's being recorded now, or why the window in front isn't.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recording {
    pub window: Option<Target>,
    /// An app on the list that's still opening.
    pub waiting: Option<Target>,
    pub problem: String,
}

pub struct Dogear {
    pub store: Store,
    pub recorder: Recorder,
    /// The note being written, while the note box is open.
    pub pending: Mutex<Option<Pending>>,
    /// How tall the small box is at the bottom of its window, before the screen's scaling. None while it's large.
    pub tall: Mutex<Option<f64>>,
    /// The shortcut was pressed, and the note box isn't open yet.
    pub pressing: AtomicBool,
    /// What was asked for by pressing one again before the note box opened.
    pub pressed_again: Mutex<Option<Wanted>>,
    /// The picture of a preview film that the note you're writing in the notebook is about.
    pub film_frame: Mutex<Option<Still>>,
    /// The notes whose picture and clip are being saved, so that Quit can wait for them.
    pub saving: Saving,
    /// Why the settings are the defaults, if they couldn't be read.
    pub settings_problem: String,
    /// Why a shortcut doesn't work, if one doesn't.
    pub shortcut_problem: Mutex<String>,
    /// Held while shortcuts are turned on or off: two at once would say that the keys are taken.
    pub settling: Mutex<()>,
    /// Where the notebook opened, or was when that was last kept.
    pub placed: Mutex<Option<Place>>,
    /// The new version of Dogear, if there is one.
    pub updates: Updates,
    /// The command of a test plan that's running, if there is one.
    pub command: Now,
    /// The test run that's going on, if there is one.
    pub alone: Alone,
    /// What it's doing right now.
    pub live: Lives,
    /// Whether the apps that are running have your story put aside.
    pub stories: Stories,
    /// How the last one ended, while the line that says it is over your app.
    pub strip: Strip,
    /// What the test plan's shortcut shows.
    pub ready: Mutex<Ready>,
    /// The project and the name of the plan that the small box showed last. You know its step, even if you haven't begun.
    pub shown: Mutex<(String, String)>,
    /// The page of each project's wiki that you read last, by the project, and where you were in the app then.
    pub read: Mutex<BTreeMap<String, OnWiki>>,
    /// The page that the notebook shows: the project and the page's name.
    pub page_in_notebook: Mutex<Option<(String, String)>>,
    /// How the notes were when the notebook was last told that they changed.
    pub seen: Mutex<Option<u64>>,
    /// The apps that are running and tell Dogear about themselves.
    pub running: Mutex<Vec<Running>>,
    /// The copy of the notes in your Cloudflare account, if you have one.
    pub cloud: Cloud,
    /// The invitation that you've opened, if there is one.
    pub invitation: Invitation,
    /// The program that writes down what you say.
    pub speech: Speech,
    /// The download that it needs.
    pub getting: Getting,
    recording: Mutex<Recording>,
    settings: Mutex<Settings>,
}

impl Dogear {
    pub fn open(root: PathBuf) -> Self {
        let (settings, problem) = settings::load(&root);
        Self {
            cloud: Cloud::open(&root),
            invitation: Mutex::new(None),
            store: Store::new(root),
            recorder: Recorder::default(),
            pending: Mutex::new(None),
            tall: Mutex::new(Some(0.0)),
            pressing: AtomicBool::new(false),
            pressed_again: Mutex::new(None),
            film_frame: Mutex::new(None),
            saving: Saving::default(),
            settings_problem: problem.unwrap_or_default(),
            shortcut_problem: Mutex::new(String::new()),
            settling: Mutex::new(()),
            placed: Mutex::new(None),
            updates: Updates::default(),
            command: Now::default(),
            alone: Alone::default(),
            live: Lives::default(),
            stories: Stories::default(),
            strip: Strip::default(),
            ready: Mutex::new(Ready::default()),
            shown: Mutex::default(),
            read: Mutex::default(),
            page_in_notebook: Mutex::default(),
            seen: Mutex::new(None),
            running: Mutex::new(Vec::new()),
            speech: Speech::default(),
            getting: Getting::default(),
            recording: Mutex::new(Recording::default()),
            settings: Mutex::new(settings),
        }
    }

    /// Something about the notes or the plans is different, by what you did. The notebook reads them all again for it, so
    /// this comes once whatever you're waiting for is done.
    pub fn changed(&self, app: &AppHandle) {
        // Before the windows read them: whatever changes from here on is news again (notes.rs).
        let stamp = self.store.stamp();
        *lock(&self.seen) = Some(stamp);
        let _ = app.emit(CHANGED, ());
    }

    pub fn recording(&self) -> Recording {
        lock(&self.recording).clone()
    }

    /// Remembers what's being recorded, and tells the windows if that's news.
    pub fn set_recording(&self, app: &AppHandle, new: Recording) {
        let mut recording = lock(&self.recording);
        if *recording != new {
            *recording = new;
            drop(recording);
            let _ = app.emit(CHANGED, ());
        }
    }

    pub fn settings(&self) -> Settings {
        lock(&self.settings).clone()
    }

    /// Changes the settings and saves them. If they can't be saved, nothing changes.
    pub fn change_settings(&self, app: &AppHandle, change: impl FnOnce(&mut Settings) -> Result<()>) -> Result<()> {
        let mut settings = lock(&self.settings);
        let mut changed = settings.clone();
        change(&mut changed)?;
        settings::save(self.store.root(), &changed)?;
        *settings = changed;
        drop(settings);
        app.emit(CHANGED, ())?;
        Ok(())
    }
}
