//! A note that's being written: what was kept when the shortcut was pressed, and what's
//! missing.

use std::thread::JoinHandle;
use std::time::Duration;

use chrono::{DateTime, Local};
use serde::Serialize;

use crate::capture;
use crate::clip;
use crate::error::Result;
use crate::marks::Still;
use crate::note::{Note, words};
use crate::note_box::Wanted;
use crate::performance::Performance;
use crate::plans::ListedPlan;
use crate::preview;
use crate::ring::ClipFrame;
use crate::running::Running;
use crate::save::{Kept, LOG};
use crate::settings::Settings;
use crate::store::Listed;
use crate::target::Target;
use crate::told::{self, Told};
use crate::wiki_box::OnWiki;
use crate::windows::Room;

pub const PAUSED: &str = "Recording was paused, so there's no image or video.";
pub const TOO_SOON: &str = "The app had only just come to the front, so there's no video.";
pub const JUST_ADDED: &str = "The app was only just added, so there's no video.";

pub const NOT_LISTED: &str = "This app isn't on Dogear's list, so there's no image or video.";

/// The step of a test plan that a note is about.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OnStep {
    pub project: String,
    pub plan: String,
    /// Empty after the last step.
    pub key: String,
    /// "Step 9 of 13", or empty if it's one that somebody else does.
    pub place: String,
    /// What you're typing isn't about the step. It still says which plan you were testing.
    pub aside: bool,
    /// What you're typing is what's wrong at the step.
    pub wrong: bool,
    /// The step was showing before, so Escape goes back to it.
    pub shown: bool,
    /// The page of the wiki that it's about, or that the plan is about.
    pub page: String,
}

/// A note that's being written.
pub struct Pending {
    /// Tells one note from the next, for the window.
    pub number: i64,
    pub target: Target,
    pub pressed: DateTime<Local>,
    /// None for an app that isn't on the list: nothing of it is recorded.
    pub project: Option<String>,
    /// The shortcut was pressed again: the clip is wanted too, not only the picture.
    pub video: bool,
    pub kept: Kept,
    /// Waits for the seconds after the shortcut, then has the whole clip.
    pub whole: Option<JoinHandle<(Vec<ClipFrame>, Duration)>>,
    pub told: Told,
    /// Why a video would have no clip, or a short one.
    pub no_clip: String,
    pub problem: String,
    /// The note box is large, to draw on the picture.
    pub drawing: bool,
    /// The step you're on, if you're testing a plan.
    pub step: Option<OnStep>,
    /// The step is what's showing, or the wiki. You aren't typing a note, or not yet.
    pub reading: bool,
    /// The wiki is what's showing, or what the note began from.
    pub wiki: Option<OnWiki>,
    /// The page of a project's wiki that the note belongs to: the project, and the page's name.
    pub page: Option<(String, String)>,
    /// You're choosing another page for it.
    pub choosing: bool,
    /// You did something in the app from the step, so what's kept is from before that.
    pub went_on: bool,
    /// The step showed before the app's picture was there. It comes by itself, or once you write a note.
    pub still_to_come: bool,
    /// There's no connection, so nobody can say whether someone else is on the plan of the step.
    pub offline: bool,
}

impl OnStep {
    /// Where you are in a plan. Before you've begun it, a note is about something else.
    pub fn of(plan: ListedPlan) -> Self {
        let (place, aside, page) = (plan.place_of_note(&plan.on), !plan.begun, plan.page_at(&plan.on).to_string());
        Self { place, aside, page, project: plan.project, plan: plan.name, key: plan.on, ..Self::default() }
    }

    pub fn is_in(&self, plan: &(String, String)) -> bool {
        (&self.project, &self.plan) == (&plan.0, &plan.1)
    }

    /// The page that a note about it belongs to.
    pub fn its_page(&self) -> Option<(String, String)> {
        (!self.page.is_empty()).then(|| (self.project.clone(), self.page.clone()))
    }

    /// What you're typing is about the step.
    pub fn is_about_it(&self) -> bool {
        !self.aside && !self.place.is_empty()
    }
}

/// What the note box shows.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    number: i64,
    exe: String,
    window: String,
    /// What you call it.
    project: Option<String>,
    /// The projects there are, to choose from for an app that isn't on the list.
    pub projects: Vec<String>,
    video: bool,
    /// What switches between an image and a video.
    shortcut: String,
    /// It's the only shortcut, so it's pressed again for that.
    again: bool,
    /// The picture, small, as an address an image can have.
    picture: String,
    /// How wide and tall the full-size picture is.
    picture_size: Option<(u32, u32)>,
    /// A few pictures from the clip, very small, in order.
    strip: Vec<String>,
    /// How long the clip is, in seconds.
    seconds: f64,
    problem: String,
    /// Which step the note can be about: "Step 9 of 13". Empty if you aren't testing.
    step: String,
    /// It isn't about that one.
    aside: bool,
    /// It says what's wrong at that one.
    wrong: bool,
    /// Escape goes back to the step, or to the wiki.
    back: bool,
    /// The wiki, while that's what's showing.
    pub wiki: Option<OnWiki>,
    /// The page that the note belongs to, by its name, and what it's called. Empty if it has none.
    pub page: String,
    pub page_title: String,
    /// The project whose pages there are to choose from. Empty if it has none.
    pub pages_of: String,
    choosing: bool,
    /// Where you are in the app, as it calls that. Its pages come first.
    area: String,
    /// What shows the wiki, and what begins to choose a page while you write. Empty if there's no such shortcut.
    pub wiki_shortcut: String,
    /// You can hold a key and talk.
    pub talk: bool,
    /// The version of the plan's app, in its own words, if that's in front and says it.
    pub version: String,
    /// Shows the step from any app, and says whether a note is about it. Empty if there's no such shortcut, or nothing left to
    /// do in the plan.
    pub plan_shortcut: String,
    /// The plan, while its step is what's showing.
    pub plan: Option<ListedPlan>,
    /// The note that the step checks, or the one of them you're at.
    pub checks: Option<Listed>,
    /// All of them, if the step checks several, without the ones that are deleted.
    pub notes: Vec<Listed>,
    /// The ones you made at the step that nobody has fixed yet, the oldest first.
    pub made: Vec<Listed>,
    /// The apps that could take you to where that note was made.
    pub running: Vec<Running>,
    /// Nobody can say whether someone else is on the plan.
    pub offline: bool,
    /// Somebody else is on it, and there's another one to go on with.
    pub free: bool,
}

impl Pending {
    /// A shortcut was pressed again, or the other one.
    pub fn want(&mut self, wanted: Wanted) {
        self.video = match wanted {
            // Until the app is added there's nothing to choose from.
            Wanted::Either => self.video != self.project.is_some(),
            Wanted::Image => false,
            // At a step nobody asks to add the app.
            Wanted::Video => self.project.is_some() || self.step.is_none(),
            Wanted::Plan | Wanted::Wiki => self.video,
        };
        self.choosing = wanted == Wanted::Wiki && !self.reading && !self.choosing;
        // What's wrong at a step is always about it.
        if let Some(step) = self.step.as_mut().filter(|step| wanted == Wanted::Plan && !self.reading && !step.wrong) {
            step.aside = !step.aside && !step.place.is_empty();
            if !step.aside && self.page.is_none() {
                self.page = step.its_page();
            }
        }
    }

    /// What there is to read in the box. None while you write a note.
    pub fn showing(&self) -> Option<Wanted> {
        self.reading.then_some(if self.wiki.is_some() { Wanted::Wiki } else { Wanted::Plan })
    }

    /// From the wiki to a note, on the page that's open.
    pub fn write_on_page(&mut self) {
        let Some(wiki) = &self.wiki else { return };
        (self.reading, self.video, self.step) = (false, false, None);
        self.page = (!wiki.page.is_empty()).then(|| (wiki.project.clone(), wiki.page.clone()));
    }

    /// The page that the note belongs to. The one that your test plan is about has nothing to do with another app.
    pub fn its_page(&self) -> Option<&(String, String)> {
        let own = self.project.as_ref().filter(|_| self.step.as_ref().is_some_and(|step| step.aside));
        self.page.as_ref().filter(|(project, _)| own.is_none_or(|own| own == project))
    }

    /// From the step to a note about it.
    pub fn write(&mut self, wrong: bool) {
        self.reading = false;
        self.video = false;
        if let Some(step) = self.step.as_mut() {
            (step.wrong, step.shown, step.aside) = (wrong, true, false);
            self.page = step.its_page();
        }
    }

    /// The project the note goes to: the one of its page, or the plan's at a step. One about something else goes to the
    /// project of its app.
    pub fn goes_to(&self) -> Option<&str> {
        let own = self.project.as_deref();
        let page = self.its_page().map(|(project, _)| project.as_str());
        let step = self.step.as_ref().filter(|step| !step.aside || own.is_none());
        let wiki = || self.wiki.as_ref().map(|wiki| wiki.project.as_str());
        page.or(step.map(|step| step.project.as_str())).or(own).or_else(wiki)
    }

    pub fn view(&self, settings: &Settings) -> View {
        let two = settings.two_shortcuts();
        let shortcut = if two && !self.video { &settings.video_shortcut } else { &settings.shortcut };
        // They take a moment, and a step doesn't show them.
        let still = self.kept.still.as_ref().filter(|_| !self.reading);
        let can_be_about_it = !self.reading && self.step.as_ref().is_some_and(|step| !step.place.is_empty());
        let strip = if self.reading { Vec::new() } else { clip::strip(&self.kept.frames, self.kept.length) };
        View {
            number: self.number,
            exe: self.target.exe.clone(),
            window: self.target.title.clone(),
            project: self.goes_to().map(|project| settings.name_of(project).to_string()),
            projects: Vec::new(),
            video: self.video,
            shortcut: shortcut.clone(),
            again: !two,
            picture: still.and_then(preview::small).unwrap_or_default(),
            picture_size: self.picture_size(),
            strip: strip.iter().filter_map(|jpeg| preview::tiny(jpeg)).collect(),
            seconds: self.kept.length.as_secs_f64(),
            problem: self.problem(),
            step: self.step.as_ref().map(|step| step.place.clone()).unwrap_or_default(),
            aside: self.step.as_ref().is_some_and(|step| step.aside),
            wrong: self.step.as_ref().is_some_and(|step| step.wrong),
            back: self.wiki.is_some() || self.step.as_ref().is_some_and(|step| step.shown),
            wiki: self.wiki.clone().filter(|_| self.reading),
            page: self.its_page().map(|(_, page)| page.clone()).unwrap_or_default(),
            page_title: String::new(),
            pages_of: self.goes_to().unwrap_or_default().to_string(),
            choosing: self.choosing,
            area: words(self.told.place.get(told::AREA)),
            wiki_shortcut: String::new(),
            talk: false,
            version: String::new(),
            plan_shortcut: if can_be_about_it { settings.plan_shortcut.clone() } else { String::new() },
            plan: None,
            checks: None,
            notes: Vec::new(),
            made: Vec::new(),
            running: Vec::new(),
            offline: false,
            free: false,
        }
    }

    fn picture_size(&self) -> Option<(u32, u32)> {
        self.kept.still.as_ref().map(|still| (still.width, still.height))
    }

    /// What the note box has to have room for: the picture you're drawing on, the step, or your words.
    pub fn needs(&self) -> Room {
        self.picture_size().filter(|_| self.drawing).map_or(Room::Small, Room::Large)
    }

    pub fn note(&self, text: &str) -> Note {
        let step = self.step.as_ref().filter(|step| self.goes_to() == Some(&step.project));
        Note {
            text: text.to_string(),
            app: self.target.exe.clone(),
            window: self.target.title.clone(),
            at: self.pressed.to_rfc3339(),
            clip_seconds: if self.video { self.kept.length.as_secs_f64() } else { 0.0 },
            problem: self.problem(),
            branch: self.told.branch.clone(),
            log: if self.told.log.is_empty() { String::new() } else { LOG.into() },
            place: self.told.place.clone(),
            plan: step.map(|step| step.plan.clone()).unwrap_or_default(),
            step: step.filter(|step| step.is_about_it()).map(|step| step.key.clone()).unwrap_or_default(),
            page: self.its_page().map(|(_, page)| page.clone()).unwrap_or_default(),
            ..Note::default()
        }
    }

    /// What's missing. An image has no clip to miss.
    fn problem(&self) -> String {
        let no_clip = if self.video { self.no_clip.as_str() } else { "" };
        [no_clip, &self.problem, &self.told.problem].into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ")
    }

    /// What there is to save at once: the log, how fast the app ran, and the picture.
    pub fn so_far(&mut self) -> &Kept {
        self.kept.log = std::mem::take(&mut self.told.log);
        self.kept.performance = Performance::of(&self.told.place);
        &self.kept
    }

    /// What there is to save, once the seconds after the shortcut have gone by.
    pub fn finished(self) -> Kept {
        let mut kept = self.kept;
        if !self.video {
            kept.frames.clear();
            return kept;
        }
        // It ends sooner if the app closed, or you went elsewhere for a while.
        let whole = self.whole.and_then(|whole| whole.join().ok());
        if let Some((frames, length)) = whole.filter(|(_, length)| *length > kept.length) {
            kept.after = length - kept.length;
            (kept.frames, kept.length) = (frames, length);
        }
        kept
    }

    /// Takes the full-size picture, or says why there isn't one.
    pub fn take_still(&mut self) {
        self.has_still(capture::still(self.target.hwnd));
    }

    pub fn has_still(&mut self, still: Result<Still>) {
        match still {
            Ok(still) => self.kept.still = Some(still),
            Err(problem) => self.problem = problem.to_string(),
        }
    }
}

/// Why the clip is shorter than it's set to be. Recording starts again after you've been in
/// another window, so soon after that there isn't much of it.
pub fn cut_short(recorded: Duration, wanted: Duration) -> String {
    let seconds = recorded.as_secs_f64().round();
    if recorded + Duration::from_secs(1) >= wanted {
        String::new()
    } else if seconds < 1.0 {
        TOO_SOON.into()
    } else {
        let s = if seconds == 1.0 { "" } else { "s" };
        format!("This window had only been in front for {seconds} second{s}, so the video is that short.")
    }
}

#[cfg(test)]
#[path = "pending_tests.rs"]
mod tests;
