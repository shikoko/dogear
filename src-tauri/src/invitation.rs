//! An invitation that you've opened. Its link starts Dogear with `dogear://join/…` (copy/src/shared/link.rs), or tells the
//! one that's open. Nothing is joined until you press Join, and nothing goes there before that.

use std::sync::Mutex;
use std::thread;

use dogear_copy::server::Server;
use dogear_copy::shared::{About, Link, settle_in};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::error::{Error, Result};
use crate::people_page::{call, said, waiting};
use crate::state::Dogear;
use crate::together::TOGETHER;
use crate::turns::lock;
use crate::{person_key, preview, windows};

/// Where the picture of an invitation comes first. The dot keeps it from being taken for a project.
const PICTURE: &str = ".invitation";

#[derive(Clone)]
pub struct Opened {
    link: Link,
    /// None while it's asked.
    about: Option<std::result::Result<About, String>>,
    /// A picture of the project, as the page can show it. It comes after the rest.
    picture: String,
}

pub type Invitation = Mutex<Option<Opened>>;

/// What the notebook shows of it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Invited {
    about: Option<About>,
    picture: String,
    /// Why it doesn't work.
    problem: String,
    /// The folder of the project here, if you're in it already.
    here: Option<String>,
}

/// Dogear was started with these, or somebody opened something with it while it was open.
pub fn from(app: &AppHandle, args: &[String]) {
    let Some(link) = args.iter().find_map(|arg| Link::read(arg)) else { return };
    let app = app.clone();
    *lock(&app.state::<Dogear>().invitation) = Some(Opened { link: link.clone(), about: None, picture: String::new() });
    let _ = app.emit(TOGETHER, ());
    windows::show_notebook(&app);
    thread::spawn(move || {
        let dogear = app.state::<Dogear>();
        let learn = |learned: &dyn Fn(&mut Opened)| {
            // You may have opened another one meanwhile.
            lock(&dogear.invitation).as_mut().filter(|it| it.link == link).map(learned);
            let _ = app.emit(TOGETHER, ());
        };
        let found = server(&dogear, &link).and_then(|server| {
            let about = server.about(&link.code).map_err(said)?;
            Ok((server, about))
        });
        let about = found.as_ref().map(|(_, about)| about.clone()).map_err(ToString::to_string);
        learn(&|opened| opened.about = Some(about.clone()));
        if let Some(picture) = found.ok().and_then(|(server, _)| picture(&dogear, &server, &link)) {
            learn(&|opened| opened.picture.clone_from(&picture));
        }
    });
}

/// The server that an invitation is from. It's shown who you are only if it knows you already.
fn server(dogear: &Dogear, link: &Link) -> Result<Server> {
    let kept = dogear.cloud.known().kept.clone();
    if kept.made.is_some_and(|made| made.address == link.at) {
        return Err(Error::said("This is your own invitation. Send its link to someone else."));
    }
    let known = kept.shared.iter().any(|it| it.at == link.at);
    let secret = if known { person_key::or_new(&link.at)? } else { String::new() };
    Server::new(&link.at, &secret).map_err(said)
}

/// The page is as good without it.
fn picture(dogear: &Dogear, server: &Server, link: &Link) -> Option<String> {
    let file = dogear.store.root().join(PICTURE);
    let came = server.picture(&link.code, &file).unwrap_or(false);
    let picture = came.then(|| std::fs::read(&file).ok()).flatten();
    let _ = std::fs::remove_file(&file);
    preview::large(&picture?)
}

#[tauri::command(async)]
pub fn invitation(dogear: State<'_, Dogear>) -> Option<Invited> {
    let opened = lock(&dogear.invitation).clone()?;
    let about = opened.about.as_ref().and_then(|it| it.as_ref().ok()).cloned();
    let problem = opened.about.and_then(std::result::Result::err).unwrap_or_default();
    let known = dogear.cloud.known();
    let is_it =
        |project: &str, at: &str| about.as_ref().is_some_and(|it| it.project == project) && at == opened.link.at;
    let here = known.kept.shared.iter().find(|it| is_it(&it.there, &it.at)).map(|it| it.here.clone());
    Some(Invited { about, picture: opened.picture, problem, here })
}

/// Puts the invitation away. Its link still works.
#[tauri::command(async)]
pub fn not_now(app: AppHandle, dogear: State<'_, Dogear>) -> Result<()> {
    *lock(&dogear.invitation) = None;
    Ok(app.emit(TOGETHER, ())?)
}

/// Joins the project, and gives the name of its folder here. `exe` is the app that it's about on this PC.
#[tauri::command(async)]
pub fn join_project(app: AppHandle, dogear: State<'_, Dogear>, name: String, exe: Option<String>) -> Result<String> {
    waiting(|| {
        let opened = lock(&dogear.invitation).clone();
        let Some(Opened { link, about: Some(Ok(about)), .. }) = opened else {
            return Err(Error::said("Open the link of the invitation again."));
        };
        let _still = dogear.cloud.still();
        call(&app, &dogear, &name)?;
        let called = dogear.cloud.known().kept.called.clone();
        let secret = person_key::or_new(&link.at)?;
        let server = Server::new(&link.at, &secret).map_err(said)?;
        let me = server.join(&link.code, &called).map_err(said)?.me;
        let mut joined = None;
        dogear.change_settings(&app, |settings| {
            joined = Some(settle_in(settings, dogear.store.root(), &link.at, &about, exe.as_deref()));
            Ok(())
        })?;
        let Some(mut joined) = joined else { return Err(Error::said("The project couldn't be added.")) };
        joined.me = me;
        let here = joined.here.clone();
        // It's among the projects from now on, also while nothing of it is here yet.
        std::fs::create_dir_all(dogear.store.root().join(&here))?;
        let mut saved = Ok(());
        dogear.cloud.ask(&app, |known| {
            known.kept.shared.push(joined);
            saved = known.kept.save(dogear.store.root());
        });
        saved.map_err(said)?;
        *lock(&dogear.invitation) = None;
        app.emit(TOGETHER, ())?;
        Ok(here)
    })
}
