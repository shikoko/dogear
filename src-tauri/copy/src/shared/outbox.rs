//! Sends the files of a change to the cloud's storage, before the change itself. If somebody else was quicker with a change,
//! they needn't be sent again.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::path::PathBuf;

use dogear_notes::mcp::pictures::small;
use reqwest::blocking::Body;

use super::asks::Edit;
use crate::Result;
use crate::server::Server;
use crate::what::{Item, What};

/// A file by its path, and which one it is.
type Which = (String, String);

#[derive(Default)]
pub(super) struct Outbox {
    /// The key of each one that's in the storage.
    sent: HashMap<Which, String>,
    /// Pictures that can't be made smaller. That isn't tried again.
    hopeless: HashSet<Which>,
}

/// A file or words, ready to be put in their place there.
pub(super) struct Ready {
    /// Its number isn't in it yet, and its path is the one in the project's folder.
    pub edit: Edit,
    pub stamp: String,
    pub size: u64,
}

enum Contents {
    File(PathBuf),
    Bytes(Vec<u8>),
}

impl Outbox {
    /// None if there's no room for them. `project` is its name there.
    pub fn send(&mut self, server: &Server, project: &str, items: Vec<Item>) -> Result<Option<Vec<Ready>>> {
        let (mut ready, mut files) = (Vec::new(), Vec::new());
        for Item { path, stamp, size, what } in items {
            let which = (path.clone(), stamp.clone());
            let key = self.sent.get(&which).cloned();
            let contents = match what {
                _ if key.is_some() || self.hopeless.contains(&which) => None,
                What::Words(_) => None,
                What::File(ref file) => Some((size, Contents::File(file.clone()))),
                What::Smaller(ref folder, ref name) => match small(folder, name) {
                    Ok(jpeg) => Some((jpeg.len() as u64, Contents::Bytes(jpeg))),
                    // An AI can still download it as it is.
                    Err(_) => {
                        self.hopeless.insert(which);
                        continue;
                    }
                },
            };
            let text = if let What::Words(words) = what { Some(words) } else { None };
            if contents.is_none() && text.is_none() && key.is_none() {
                continue;
            }
            let one = Ready { edit: Edit { path, text, key, ..Edit::default() }, stamp, size };
            match contents {
                Some((size, contents)) => files.push((Ready { size, ..one }, contents)),
                None => ready.push(one),
            }
        }
        let sizes: Vec<_> = files.iter().map(|(one, _)| one.size).collect();
        if !sizes.is_empty() {
            let Some(rooms) = server.shared_room(project, &sizes)? else { return Ok(None) };
            for ((mut one, contents), room) in files.into_iter().zip(rooms) {
                let body = match contents {
                    Contents::Bytes(bytes) => Body::from(bytes),
                    Contents::File(file) => Body::sized(File::open(file)?, one.size),
                };
                server.send(&room, one.size, body)?;
                self.sent.insert((one.edit.path.clone(), one.stamp.clone()), room.key.clone());
                one.edit.key = Some(room.key);
                ready.push(one);
            }
        }
        Ok(Some(ready))
    }

    /// They're in their place, or what was sent is too old to be put there.
    pub fn forget<'a>(&mut self, paths: impl IntoIterator<Item = &'a str>) {
        let paths: HashSet<_> = paths.into_iter().collect();
        self.sent.retain(|(path, _), _| !paths.contains(path.as_str()));
    }

    pub fn is_hopeless(&self, item: &Item) -> bool {
        self.hopeless.contains(&(item.path.clone(), item.stamp.clone()))
    }
}
