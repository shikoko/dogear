//! The pictures that the person added to the steps of a test plan, for an AI. `read_results` gives the path of each, and the
//! same tools that show a note's pictures take it.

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

/// Pictures of one plan.
pub(super) struct Asked {
    /// Where they are, from the folder with the notes: "Town/plans/rain.pictures".
    pub(super) folder: String,
    pub(super) names: Vec<String>,
    /// How many more there are, if none was asked for by its name.
    more: usize,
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

/// The plan's pictures with these names, or the first ones that are of its steps as they are now.
fn asked_for(store: &Store, project: &str, name: &str, asked: &[&str]) -> Result<Asked> {
    let plan = store.plan(project, name)?;
    let known: BTreeSet<_> = store.given(&plan)?.pictures.into_keys().collect();
    let mut names: Vec<String> = Vec::new();
    for asked in asked {
        // It can be a path, too.
        let name = asked.trim().rsplit(['/', '\\']).next().unwrap_or_default();
        if !known.contains(name) {
            return Err(Error::said(format!(
                "That plan has no picture called \"{name}\". The person may have deleted it. `read_results` gives the ones \
                 there are."
            )));
        }
        names.push(name.into());
    }
    if names.len() > AT_ONCE {
        return Err(Error::said(format!("Ask for up to {AT_ONCE} pictures at once.")));
    }
    let mut more = 0;
    if names.is_empty() {
        let all: BTreeSet<_> = plan.pictures.values().flatten().map(|picture| picture.name.clone()).collect();
        if all.is_empty() {
            return Err(Error::said("That plan has no pictures."));
        }
        more = all.len().saturating_sub(AT_ONCE);
        names = all.into_iter().take(AT_ONCE).collect();
    }
    let folder = store.pictures_folder(project, name)?;
    let folder = folder.strip_prefix(store.root()).ok().and_then(names_in).unwrap_or_default().join("/");
    Ok(Asked { folder, names, more })
}

impl Server {
    /// None if this isn't the path of a plan's pictures.
    pub(super) fn of_a_plan(&self, named: &str, asked: &[String]) -> Option<Result<Asked>> {
        let path = Path::new(named.trim().trim_matches(['`', '"']));
        let parts = names_in(path.strip_prefix(self.store.root()).unwrap_or(path))?;
        let [project, "plans", folder, file @ ..] = parts.as_slice() else { return None };
        let name = folder.strip_suffix(PICTURES)?.strip_suffix('.')?;
        let asked: Vec<&str> =
            if asked.is_empty() { file.to_vec() } else { asked.iter().map(String::as_str).collect() };
        Some(asked_for(&self.store, project, name, &asked))
    }

    pub(super) fn see(&self, asked: &Asked) -> Result<Vec<ContentBlock>> {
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
