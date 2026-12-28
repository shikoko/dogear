use std::fs;
use std::process::Command;

use chrono::Local;
use serde_json::json;

use super::*;
use crate::on_pc::{self, All};
use crate::settings::{self, Settings};
use crate::store::Store;

fn at(time: &str) -> DateTime<FixedOffset> {
    DateTime::parse_from_rfc3339(&format!("2026-12-28T{time}:00+02:00")).unwrap()
}

/// Read at 20:40.
fn town() -> OnPc {
    let git = Git {
        branch: "feature/rain".into(),
        commit: "3f9c2b7e1d4a5068b9c7d2e1f0a3b4c5d6e7f809".into(),
        upstream: "origin/feature/rain".into(),
        ahead: Some(1),
        behind: Some(3),
        fetched: Some(at("17:30")),
        uncommitted: 3,
        files: vec!["Config/Town.ini (changed)".into(), "Content/Lamp.uasset (new)".into()],
    };
    let ran = Ran { version: "0.4.12".into(), at: at("20:20"), ..Ran::default() };
    OnPc { at: Some(at("20:40")), folder: "D:\\Town".into(), git: Some(git), ran: Some(ran), ..OnPc::default() }
}

#[test]
fn it_says_everything_in_a_few_lines() {
    let expected = "Town on the person's computer, read 2 minutes ago (2026-12-28 20:40 +02:00).

- Folder: `D:\\Town`
- Branch: `feature/rain`
- Commit: `3f9c2b7e1d4a5068b9c7d2e1f0a3b4c5d6e7f809`
- Remote: 1 commit ahead of `origin/feature/rain` and 3 behind it, as of the last fetch, 3 hours ago (2026-12-28 17:30 +02:00)
- App: version `0.4.12`, last seen running 22 minutes ago (2026-12-28 20:20 +02:00)

3 files aren't committed:

- Config/Town.ini (changed)
- Content/Lamp.uasset (new)
- And 1 more.
";
    assert_eq!(words("Town", &town(), at("20:42")), expected);
}

#[test]
fn it_says_when_the_computer_has_been_off_since() {
    let off = "since then the computer has been off";
    assert!(!words("Town", &town(), at("20:46")).contains(off));
    let later = words("Town", &town(), at("22:40"));
    assert!(later.contains("read 2 hours ago") && later.contains(off), "{later}");
    // The clocks of two computers aren't quite the same.
    assert!(words("Town", &town(), at("20:39")).contains("read just now"));
}

#[test]
fn whats_missing_is_said() {
    let with = |change: fn(&mut OnPc)| {
        let mut pc = town();
        change(&mut pc);
        words("Town", &pc, at("20:40"))
    };
    let git = |change: fn(&mut Git)| {
        let mut pc = town();
        pc.git.iter_mut().for_each(change);
        words("Town", &pc, at("20:40"))
    };
    assert!(with(|pc| *pc = OnPc::default()).contains("doesn't know where the project's folder is"));
    assert!(
        with(|pc| (pc.git, pc.problem) = (None, "There's no git in D:\\Town.".into())).contains("Git: There's no git")
    );
    assert!(with(|pc| pc.ran = None).contains("hasn't seen it run yet"));
    assert!(
        with(|pc| pc.ran = Some(Ran { at: at("20:40"), ..Ran::default() }))
            .contains("it doesn't say its version, last")
    );
    assert!(git(|git| git.branch.clear()).contains("Branch: none, only a commit"));
    assert!(git(|git| git.upstream.clear()).contains("it may not be pushed"));
    assert!(git(|git| (git.ahead, git.behind) = (None, None)).contains("`origin/feature/rain` isn't there any more"));
    assert!(
        git(|git| (git.ahead, git.behind) = (Some(0), Some(0))).contains("Remote: the same as `origin/feature/rain`")
    );
    assert!(git(|git| git.fetched = None).contains("When that was isn't known"));
    assert!(git(|git| (git.uncommitted, git.files) = (0, Vec::new())).ends_with("\n\nEverything is committed.\n"));
}

/// On the person's computer it asks git itself, also while Dogear is closed.
#[test]
fn on_the_computer_its_read_right_away() {
    let folder = tempfile::tempdir().unwrap();
    let (root, code) = (folder.path().join("Dogear"), folder.path().join("code"));
    fs::create_dir_all(&code).unwrap();
    assert!(Command::new("git").args(["init", "--quiet", "-b", "rain"]).current_dir(&code).status().unwrap().success());
    fs::write(code.join("lamps.txt"), "a secret").unwrap();
    let mut settings = Settings::default();
    settings.add("town.exe", "Town").unwrap();
    settings::save(&root, &settings).unwrap();
    let server = Server::new(Store::new(root.clone()));
    assert!(server.pc("Village").is_err());
    assert!(server.pc("town").unwrap().contains("doesn't know where the project's folder is"));

    // The app says where it is, until the person chooses another folder.
    let said = json!({ "version": "0.4.12", "folder": code, "commit": "3f9c2b7e", "builtAt": "today" });
    let ran = Ran::now(said.as_object().unwrap(), Local::now().fixed_offset());
    on_pc::save(&root, &All::from([("Town".into(), OnPc { ran: Some(ran), ..OnPc::default() })])).unwrap();
    let page = server.pc("Town").unwrap();
    for part in ["read just now", "Branch: `rain`", "Commit: none yet", "- lamps.txt (new)", "version `0.4.12`"] {
        assert!(page.contains(part), "{part}: {page}");
    }
    assert!(page.contains("made from commit `3f9c2b7e`, built at today") && !page.contains("secret"), "{page}");
    settings.folders.insert("Town".into(), folder.path().join("gone").display().to_string());
    settings::save(&root, &settings).unwrap();
    assert!(server.pc("Town").unwrap().contains("Git: There's no git in "));
}
