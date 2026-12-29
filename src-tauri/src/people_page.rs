//! What the notebook shows about the people in the shared projects, and asks of them: inviting, removing, and leaving.

use std::collections::BTreeSet;
use std::thread;
use std::time::Duration;

use dogear_copy::server::Server;
use dogear_copy::shared::{Invited, Member, Person, Together, to_send};
use dogear_copy::{Kept, Problem};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::error::{Error, Result};
use crate::person_key;
use crate::state::Dogear;
use crate::together::{TOGETHER, Went, leave_here};

/// How often it asks again when an AI is busy in a project that you begin to share.
const TRIES: usize = 10;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct People {
    /// What you're called. Empty until you've said it.
    called: String,
    /// Your own cloud copy is on, so you can share your projects.
    can_share: bool,
    projects: Vec<Project>,
    /// The names of the ones that this PC isn't in any more, since Dogear was opened.
    out: Vec<String>,
}

/// A shared project.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Project {
    /// Its folder's name.
    project: String,
    mine: bool,
    /// Which cloud copy it's in: people have the same number in all the projects there.
    at: String,
    me: u32,
    /// Everyone who's in it or was, with what they're called.
    people: Vec<Person>,
    members: Vec<Member>,
    invited: Vec<Invited>,
    /// Notes that don't fit.
    waiting: usize,
    /// Notes that are still to come or to be sent.
    left: usize,
    offline: bool,
    problem: String,
}

/// In the words that it can be shown in.
pub fn said(problem: impl std::fmt::Display) -> Error {
    Error::said(problem.to_string())
}

#[tauri::command(async)]
pub fn people(dogear: State<'_, Dogear>) -> People {
    let known = dogear.cloud.known();
    let of = |it: &Together| {
        let Went { offline, problem, left } = known.went.get(&it.at).cloned().unwrap_or_default();
        Project {
            project: it.here.clone(),
            mine: it.is_mine(),
            at: it.at.clone(),
            me: it.me,
            people: it.people.clone(),
            members: it.now.members.clone(),
            invited: it.now.invited.clone(),
            waiting: it.now.waiting,
            left,
            offline,
            problem: if problem.is_empty() { it.now.problem.clone() } else { problem },
        }
    };
    People {
        called: known.kept.called.clone(),
        can_share: known.kept.made.is_some() && known.step.is_empty(),
        projects: known.kept.shared.iter().map(of).collect(),
        out: known.out.clone(),
    }
}

/// You've read which projects this PC isn't in any more.
#[tauri::command(async)]
pub fn seen_out(app: AppHandle, dogear: State<'_, Dogear>) -> Result<()> {
    dogear.cloud.known().out.clear();
    Ok(app.emit(TOGETHER, ())?)
}

/// Changes what's kept, and tells the windows and the thread.
fn change(app: &AppHandle, dogear: &Dogear, change: impl FnOnce(&mut Kept)) -> Result<()> {
    let mut saved = Ok(());
    dogear.cloud.ask(app, |known| {
        change(&mut known.kept);
        saved = known.kept.save(dogear.store.root());
    });
    app.emit(TOGETHER, ())?;
    saved.map_err(said)
}

/// The same for one of the shared projects.
fn change_one(app: &AppHandle, dogear: &Dogear, project: &str, with: impl FnOnce(&mut Together)) -> Result<()> {
    change(app, dogear, |kept| {
        if let Some(it) = kept.shared.iter_mut().find(|it| it.here == project) {
            with(it);
        }
    })
}

/// For a command that waits for a server's answer. Commands share a few threads, which mustn't wait, so the others move to
/// another one meanwhile.
pub fn waiting<T>(work: impl FnOnce() -> T) -> T {
    tokio::task::block_in_place(work)
}

/// A shared project, and the server that it's on.
pub fn find(dogear: &Dogear, project: &str) -> Result<(Together, Server)> {
    let kept = dogear.cloud.known().kept.clone();
    let it = kept.together(project).cloned().ok_or_else(|| Error::said("This project isn't shared any more."))?;
    let server = person_key::server(&kept, &it.at).map_err(said)?;
    Ok((it, server))
}

/// Says what you're called, wherever you share a project.
pub fn call(app: &AppHandle, dogear: &Dogear, name: &str) -> Result<()> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let kept = dogear.cloud.known().kept.clone();
    if name.is_empty() {
        return Err(Error::said("Say what you're called."));
    }
    if name == kept.called {
        return Ok(());
    }
    let places: BTreeSet<_> = kept.shared.iter().map(|it| it.at.as_str()).collect();
    let servers =
        places.into_iter().map(|at| person_key::server(&kept, at).map_err(said)).collect::<Result<Vec<_>>>()?;
    for (at, server) in servers.iter().enumerate() {
        if let Err(problem) = server.call_me(&name) {
            // Somebody there has the name. You're called the same everywhere, so it's as it was.
            for before in &servers[..at] {
                let _ = before.call_me(&kept.called);
            }
            return Err(said(problem));
        }
    }
    change(app, dogear, |kept| kept.called = name)
}

#[tauri::command(async)]
pub fn call_me(app: AppHandle, dogear: State<'_, Dogear>, name: String) -> Result<()> {
    waiting(|| call(&app, &dogear, &name))
}

/// Makes an invitation, and gives the link to send. The first one shares the project.
#[tauri::command(async)]
pub fn invite(app: AppHandle, dogear: State<'_, Dogear>, project: String, called: String) -> Result<String> {
    waiting(|| {
        call(&app, &dogear, &called)?;
        let kept = dogear.cloud.known().kept.clone();
        let Some(address) = kept.made.as_ref().map(|made| made.address.clone()) else {
            return Err(Error::said("Set up the cloud copy first. That's how the others get the project."));
        };
        match kept.together(&project) {
            Some(it) if !it.is_mine() => {
                return Err(Error::said("Only the one who shares the project can invite someone."));
            }
            Some(_) => {}
            None => share(&app, &dogear, &kept, &project)?,
        }
        let (_, server) = find(&dogear, &project)?;
        let invitation = server.invite(&project).map_err(said)?;
        change_one(&app, &dogear, &project, |it| it.now.invited.push(invitation.invited))?;
        Ok(to_send(&address, &invitation.code))
    })
}

fn share(app: &AppHandle, dogear: &Dogear, kept: &Kept, project: &str) -> Result<()> {
    let server = person_key::server(kept, "").map_err(said)?;
    let name = dogear.settings().name_of(project).to_string();
    for _ in 0..TRIES {
        {
            // Nothing is sent in the old way once it's shared.
            let _still = dogear.cloud.still();
            if server.share(project, &name, &kept.called).map_err(said)? {
                return change(app, dogear, |kept| kept.share(project));
            }
        }
        // What an AI did there is done here first.
        thread::sleep(Duration::from_secs(2));
    }
    Err(Error::said("Your AI is busy in this project. Try again in a minute."))
}

#[tauri::command(async)]
pub fn take_back(app: AppHandle, dogear: State<'_, Dogear>, project: String, invited: u32) -> Result<()> {
    waiting(|| {
        let (it, server) = find(&dogear, &project)?;
        server.take_back(&it.there, invited).map_err(said)?;
        change_one(&app, &dogear, &project, |it| it.now.invited.retain(|one| one.id != invited))
    })
}

#[tauri::command(async)]
pub fn remove_person(app: AppHandle, dogear: State<'_, Dogear>, project: String, person: u32) -> Result<()> {
    waiting(|| {
        let (it, server) = find(&dogear, &project)?;
        server.remove(&it.there, person).map_err(said)?;
        change_one(&app, &dogear, &project, |it| it.now.members.retain(|member| member.person != person))
    })
}

#[tauri::command(async)]
pub fn does_git(app: AppHandle, dogear: State<'_, Dogear>, project: String, person: u32, does: bool) -> Result<()> {
    waiting(|| {
        let (it, server) = find(&dogear, &project)?;
        server.does_git(&it.there, person, does).map_err(said)?;
        change_one(&app, &dogear, &project, |it| {
            it.now.members.iter_mut().filter(|member| member.person == person).for_each(|member| member.git = does);
        })
    })
}

/// The project is only yours again. It stays here, and in your cloud copy.
#[tauri::command(async)]
pub fn stop_sharing(app: AppHandle, dogear: State<'_, Dogear>, project: String) -> Result<()> {
    waiting(|| {
        let _still = dogear.cloud.still();
        let (it, server) = find(&dogear, &project)?;
        server.unshare(&it.there).map_err(said)?;
        leave_here(&app, &dogear, &it);
        change(&app, &dogear, |kept| drop(kept.apart(&project)))
    })
}

/// Takes somebody else's project off this PC. The server may be gone for good, so it isn't waited for.
#[tauri::command(async)]
pub fn leave_project(app: AppHandle, dogear: State<'_, Dogear>, project: String) -> Result<()> {
    waiting(|| {
        let _still = dogear.cloud.still();
        let kept = dogear.cloud.known().kept.clone();
        let Some(it) = kept.together(&project).filter(|it| !it.is_mine()) else {
            return Err(Error::said("This project isn't shared any more."));
        };
        match person_key::server(&kept, &it.at).and_then(|server| server.leave(&it.there)) {
            // It says so if you aren't in it any more, too.
            Ok(()) | Err(Problem::Offline | Problem::Said(_) | Problem::Here(_)) => {}
            Err(problem) => return Err(said(problem)),
        }
        change(&app, &dogear, |kept| drop(kept.apart(&project)))?;
        let problem = leave_here(&app, &dogear, it);
        // You know that you left it.
        dogear.cloud.known().out.pop();
        if problem.is_empty() { Ok(()) } else { Err(Error::said(problem)) }
    })
}
