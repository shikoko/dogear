//! A test run on its way through the real server (cloud/tests/serve.ts): to an AI that reads it, and to everyone in a shared
//! project.

#![allow(clippy::unwrap_used, reason = "a test may stop where it fails")]

use std::collections::BTreeMap;
use std::fs;

use chrono::{DateTime, Local, TimeDelta};
use dogear_copy::server::Server;
use dogear_copy::shared::{Following, Shares};
use dogear_notes::settings::Settings;
use dogear_notes::store::Store;
use dogear_notes::test_run::{Cut, RanCommand, RanStep, Starts};
use serde_json::json;

mod there;
use there::{There, picture};

const PLAN: &str =
    "# Rain\nBranch: rain\n\n- Rain [id: wet]\n  Do: `weather rain`\n- Sun [id: dry]\n  Do: `weather clear`\n";

fn store() -> (tempfile::TempDir, Store) {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::new(folder.path().join("notes"));
    (folder, store)
}

/// A run of one step, whose files are called this.
fn run(store: &Store, project: &str, name: &str, at: DateTime<Local>) {
    let folder =
        store.begin_test_run(project, "rain", Starts { version: "0.4.1".into(), ..Starts::default() }, at).unwrap();
    store.run_goes_to(project, "rain", "wet").unwrap();
    picture(&folder.join(format!("{name}-1.jpg")), 3);
    for ending in ["mp4", "txt"] {
        fs::write(folder.join(format!("{name}.{ending}")), name.repeat(20)).unwrap();
    }
    let ran = RanStep {
        step: "wet".into(),
        film: format!("{name}.mp4"),
        moments: vec![format!("{name}-1.jpg")],
        printed: format!("{name}.txt"),
        lines: 1,
        commands: vec![RanCommand { command: "weather rain".into(), ..RanCommand::default() }],
        ..RanStep::default()
    };
    store.keep_ran(project, "rain", ran).unwrap();
    store.end_test_run(project, "rain", Some(Cut::Closed), at + TimeDelta::minutes(1)).unwrap();
}

#[test]
fn an_ai_in_the_cloud_reads_it_and_gets_the_film() {
    let Some(mut there) = There::start() else { return };
    let (_folder, store) = store();
    store.add_plan("Town", PLAN, Local::now()).unwrap();
    run(&store, "Town", "first", Local::now());
    let town = [String::from("Town")];
    let copy = |there: &There| there.copying().round(&store, &Settings::default(), &town, &[], &mut |_| true).unwrap();
    copy(&there);
    let words = there.ai("read_run", &json!({ "project": "Town" }));
    assert!(words.contains("It did 1 of 2 steps. The app closed at \"Rain\"."), "{words}");
    let film = words.lines().find_map(|line| line.trim().strip_prefix("- Film, 0 s: ")).unwrap().to_string();
    let said = there.say(&json!({ "tool": "read_run", "with": { "project": "Town", "step": 1 } })).to_string();
    assert!(said.contains("first-1.jpg") && !said.contains("can't be shown"), "{said}");
    for (path, name) in [(film.clone(), "first.mp4"), (film.replace(".mp4", ".txt"), "first.txt")] {
        let links = there.ai("get_files", &json!({ "note": path }));
        assert!(links.contains(&format!("`{name}`")), "{links}");
    }

    // The next one takes its place there too.
    run(&store, "Town", "second", Local::now() + TimeDelta::seconds(1));
    copy(&there);
    let words = there.ai("read_run", &json!({ "project": "Town" }));
    assert!(words.contains("second.mp4") && !words.contains("first"), "{words}");
    // One from long ago is still told, without its film.
    run(&store, "Town", "old", Local::now() - TimeDelta::days(31));
    copy(&there);
    assert!(there.ai("read_run", &json!({ "project": "Town" })).contains("weather rain"));
    let said = there.say(&json!({ "tool": "read_run", "with": { "project": "Town", "step": 1 } })).to_string();
    assert!(said.contains("can't be shown"), "{said}");
}

#[test]
fn everyone_in_a_shared_project_has_it() {
    let Some(there) = There::start() else { return };
    let server = there.server();
    server.share("Town", "Lantern Town", "Bogdan").unwrap();
    let ((_one, owner), (_other, ana)) = (store(), store());
    owner.add_plan("Town", PLAN, Local::now()).unwrap();
    run(&owner, "Town", "first", Local::now());
    let mut mine = Following::new(server);
    let share = [Shares { here: "Town".into(), there: "Town".into() }];
    let round = |following: &mut Following, store: &Store| {
        let now = following.round(store, &share, &BTreeMap::new(), &mut |_| true).unwrap();
        let of = now.projects.into_values().next().unwrap().unwrap();
        assert_eq!((of.problem.as_str(), of.locked.len()), ("", 0));
    };
    round(&mut mine, &owner);
    let invitation = mine.server.invite("Town").unwrap();
    let server = Server::new(there.place("address"), &"Ana-".repeat(12)).unwrap();
    server.join(&invitation.code, "Ana").unwrap();
    let mut hers = Following::new(server);
    round(&mut hers, &ana);
    let of_ana = || ana.plan("Town", "rain").unwrap().run.unwrap();
    let run_here = of_ana();
    assert_eq!((run_here.cut, run_here.steps[0].film.as_str()), (Some(Cut::Closed), "first.mp4"));
    for name in ["first.mp4", "first.txt", "first-1.jpg"] {
        assert!(run_here.folder.join(name).is_file(), "{name}");
    }

    // She runs it again, and has the only run from then on.
    run(&ana, "Town", "second", Local::now() + TimeDelta::seconds(1));
    round(&mut hers, &ana);
    round(&mut mine, &owner);
    round(&mut hers, &ana);
    let now = owner.plan("Town", "rain").unwrap().run.unwrap();
    assert_eq!(now.steps[0].film, "second.mp4");
    assert!(now.folder.join("second.mp4").is_file() && !now.folder.join("first.mp4").exists());
    assert_eq!(of_ana().steps[0].film, "second.mp4");
    assert!(of_ana().folder.join("second.mp4").is_file());
}
