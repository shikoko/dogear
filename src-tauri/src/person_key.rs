//! What this Dogear shows where somebody shares a project with you. It's what makes you the same person there, so Windows
//! keeps it with your passwords, also after you leave: then you have the same name if you come back.

use dogear_copy::server::Server;
use dogear_copy::{Kept, Problem, secret};
use keyring::Entry;

use crate::cloud_key;
use crate::error::{Error, Result};

fn place(at: &str) -> Result<Entry> {
    let host = at.split_once("://").map_or(at, |(_, host)| host);
    Entry::new("Dogear", &format!("shared at {host}")).map_err(|problem| in_words(&problem))
}

fn in_words(problem: &keyring::Error) -> Error {
    match problem {
        keyring::Error::NoEntry => Error::said(
            "What lets you into this project isn't with your Windows passwords any more. Leave the project, and ask for a \
             new invitation.",
        ),
        other => Error::said(format!("Windows couldn't keep or give what lets you into this project: {other}")),
    }
}

fn get(at: &str) -> Result<String> {
    place(at)?.get_password().map_err(|problem| in_words(&problem))
}

/// The one for this server. It's made if there's none yet.
pub fn or_new(at: &str) -> Result<String> {
    let place = place(at)?;
    match place.get_password() {
        Ok(known) => Ok(known),
        Err(keyring::Error::NoEntry) => {
            let new = secret().map_err(|problem| Error::said(problem.to_string()))?;
            place.set_password(&new).map_err(|problem| in_words(&problem))?;
            Ok(new)
        }
        Err(problem) => Err(in_words(&problem)),
    }
}

/// The server that a shared project is on. An empty address is your own.
pub fn server(kept: &Kept, at: &str) -> dogear_copy::Result<Server> {
    if !at.is_empty() {
        return Server::new(at, &get(at)?);
    }
    let made = kept.made.as_ref().ok_or_else(|| Problem::said("Your cloud copy is off."))?;
    cloud_key::get(made)?.server(made)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn youre_the_same_person_there_every_time() {
        let at = format!("https://dogear-test-{}.workers.dev", std::process::id());
        assert!(get(&at).err().unwrap().to_string().contains("new invitation"));
        let new = or_new(&at).unwrap();
        assert!(new.len() >= 32 && or_new(&at).unwrap() == new && get(&at).unwrap() == new);
        place(&at).unwrap().delete_credential().unwrap();
    }
}
