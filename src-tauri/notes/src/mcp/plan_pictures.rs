//! The pictures that the person added to the steps of a test plan, and the files of its last test run, for an AI.
//! `read_results` and `read_run` give the path of each, and the same tools that show a note's pictures take it.

use std::collections::BTreeSet;
use std::path::{Component, Path};

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use rmcp::model::ContentBlock;

use super::Server;
use super::pictures::{AT_ONCE, small};
use crate::error::{Error, Result};
use crate::plan_pictures::PICTURES;
use crate::store::Store;
use crate::test_run::RUN;

/// Files of one plan.
pub(super) struct Asked {
    /// Where they are, from the folder with the notes: "Town/plans/rain.pictures", or "Town/plans/rain.run".
    pub(super) folder: String,
    pub(super) names: Vec<String>,
    /// How many more there are, if none was asked for by its name.
    pub(super) more: usize,
}

/// The names in a path, if there's nothing else in it.
pub(super) fn names_in(path: &Path) -> Option<Vec<&str>> {
    path.components()
        .map(|part| match part {
            Component::Normal(name) => name.to_str(),
            _ => None,
        })
        .collect()
}

/// The names that these are, if they're all there. Each can be a path, too. `gone` is what to say of one that isn't.
fn all_there(asked: &[&str], is_there: impl Fn(&str) -> bool, gone: impl Fn(&str) -> String) -> Result<Vec<String>> {
    if asked.len() > AT_ONCE {
        return Err(Error::said(format!("Ask for up to {AT_ONCE} at once.")));
    }
    let names = asked.iter().map(|asked| asked.trim().rsplit(['/', '\\']).next().unwrap_or_default());
    names.map(|name| if is_there(name) { Ok(name.into()) } else { Err(Error::said(gone(name))) }).collect()
}

/// The ones with these names, or the first of `all` if none has one.
fn first_of(store: &Store, folder: &Path, names: Vec<String>, all: Vec<String>) -> Asked {
    let more = if names.is_empty() { all.len().saturating_sub(AT_ONCE) } else { 0 };
    let names = if names.is_empty() { all.into_iter().take(AT_ONCE).collect() } else { names };
    let folder = folder.strip_prefix(store.root()).ok().and_then(names_in).unwrap_or_default().join("/");
    Asked { folder, names, more }
}

/// The plan's pictures with these names, or the first ones that are of its steps as they are now.
fn pictures_of(store: &Store, project: &str, name: &str, asked: &[&str]) -> Result<Asked> {
    let plan = store.plan(project, name)?;
    let known = store.given(&plan)?.pictures;
    let names = all_there(
        asked,
        |name| known.contains_key(name),
        |name| {
            format!(
                "That plan has no picture called \"{name}\". The person may have deleted it. `read_results` gives the ones \
             there are."
            )
        },
    )?;
    let all: BTreeSet<_> = plan.pictures.values().flatten().map(|picture| picture.name.clone()).collect();
    if names.is_empty() && all.is_empty() {
        return Err(Error::said("That plan has no pictures."));
    }
    Ok(first_of(store, &store.pictures_folder(project, name)?, names, all.into_iter().collect()))
}

/// The files of the plan's last test run with these names, or how its first steps ended.
fn files_of_a_run(store: &Store, project: &str, name: &str, asked: &[&str]) -> Result<Asked> {
    let run = store.plan(project, name)?.run.ok_or_else(|| Error::said("That plan has no test run any more."))?;
    let names = all_there(
        asked,
        |name| run.has(name),
        |name| {
            format!(
                "The last test run has no file called \"{name}\". A new run replaces the one before. `read_run` gives what there is."
            )
        },
    )?;
    let all = run.steps.iter().map(|ran| ran.picture.clone()).filter(|picture| !picture.is_empty()).collect();
    Ok(first_of(store, &run.folder, names, all))
}

impl Server {
    /// None if this isn't the path of a plan's pictures, or of what a test run kept.
    pub(super) fn of_a_plan(&self, named: &str, asked: &[String]) -> Option<Result<Asked>> {
        let path = Path::new(named.trim().trim_matches(['`', '"']));
        let parts = names_in(path.strip_prefix(self.store.root()).unwrap_or(path))?;
        let [project, "plans", folder, file @ ..] = parts.as_slice() else { return None };
        let (name, kind) = folder.rsplit_once('.')?;
        let asked: Vec<&str> =
            if asked.is_empty() { file.to_vec() } else { asked.iter().map(String::as_str).collect() };
        match kind {
            PICTURES => Some(pictures_of(&self.store, project, name, &asked)),
            RUN => Some(files_of_a_run(&self.store, project, name, &asked)),
            _ => None,
        }
    }

    pub(super) fn see(&self, asked: &Asked) -> Result<Vec<ContentBlock>> {
        if let Some(name) = asked.names.iter().find(|name| name.ends_with(".mp4") || name.ends_with(".txt")) {
            return Err(Error::said(format!(
                "\"{name}\" isn't a picture. `read_run` with the number of its step as `step` shows pictures from its film."
            )));
        }
        let mut shown = Vec::new();
        if let Some(cloud) = &self.cloud {
            shown = cloud.pictures(&asked.folder, &asked.names)?;
        } else {
            for name in &asked.names {
                let jpeg = small(&self.store.root().join(&asked.folder), name)?;
                shown.push(ContentBlock::text(format!("{name}:")));
                shown.push(ContentBlock::image(BASE64_STANDARD.encode(jpeg), "image/jpeg"));
            }
        }
        if asked.more > 0 {
            let words = format!("The plan has {} more. `read_results` gives the path of each.", asked.more);
            shown.push(ContentBlock::text(words));
        }
        Ok(shown)
    }
}
