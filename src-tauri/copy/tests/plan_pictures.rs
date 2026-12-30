//! The pictures that are added to a test plan's steps, on their way through the real server (cloud/tests/serve.ts): to an AI,
//! and to everyone in a shared project.

#![allow(clippy::unwrap_used, reason = "a test may stop where it fails")]

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use chrono::{DateTime, Local, TimeDelta};
use dogear_copy::round::Standing;
use dogear_copy::server::Server;
use dogear_copy::shared::{Following, Shares};
use dogear_notes::plan_pictures::Shot;
use dogear_notes::settings::Settings;
use dogear_notes::store::Store;
use serde_json::json;

mod there;
use there::{There, picture};

const PLAN: &str = "# Lamps\nBranch: lamps\n\n- One [id: one]\n- Two [id: two]\n";

struct Pc {
    _folder: tempfile::TempDir,
    store: Store,
    following: Following,
    shares: Vec<Shares>,
}

impl Pc {
    fn new(server: Server, here: &str) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().join("notes"));
        let shares = vec![Shares { here: here.into(), there: "Town".into() }];
        Self { _folder: folder, store, following: Following::new(server), shares }
    }

    fn here(&self) -> &str {
        &self.shares[0].here
    }

    fn round(&mut self) {
        let now = self.following.round(&self.store, &self.shares, &BTreeMap::new(), &mut |_| true).unwrap();
        let of = now.projects.into_values().next().unwrap().unwrap();
        assert_eq!((of.problem.as_str(), of.locked.len()), ("", 0));
    }

    /// Takes a picture at a step, and gives its name.
    fn take(&self, plan: &str, step: &str, at: DateTime<Local>) -> String {
        let file = self.store.root().join("made.png");
        picture(&file, 3);
        let shot = Shot { step: step.into(), words: "Dark".into(), ..Shot::default() };
        self.store.add_picture(self.here(), plan, shot, (&fs::read(file).unwrap(), Some(b"small")), at).unwrap();
        at.format("%Y-%m-%d-%H%M%S-%3f.png").to_string()
    }

    /// The names of the pictures at a step, and whether each is here.
    fn pictures(&self, plan: &str, step: &str) -> Vec<(String, bool)> {
        let plan = self.store.plan(self.here(), plan).unwrap();
        let pictures = plan.pictures.get(step).into_iter().flatten();
        pictures.map(|it| (it.name.clone(), it.file.is_file())).collect()
    }

    fn file(&self, path: &str) -> PathBuf {
        self.store.root().join(self.here()).join("plans").join(path)
    }
}

fn copied(there: &There, pc: &Pc, shared: &[String]) -> Standing {
    let town = [String::from("Town")];
    there.copying().round(&pc.store, &Settings::default(), &town, shared, &mut |_| true).unwrap()
}

#[test]
fn an_ai_sees_the_new_pictures_of_a_plan() {
    let Some(mut there) = There::start() else { return };
    let pc = Pc::new(there.server(), "Town");
    pc.store.add_plan("Town", PLAN, Local::now()).unwrap();
    let old = pc.take("lamps", "one", Local::now() - TimeDelta::days(31));
    let new = pc.take("lamps", "one", Local::now());
    copied(&there, &pc, &[]);
    let results = there.ai("read_results", &json!({ "project": "Town" }));
    let path = |name: &str| {
        let line = results.lines().find(|line| line.ends_with(name)).unwrap();
        line.trim().strip_prefix("Picture \"Dark\": ").unwrap().to_string()
    };
    let mut see = |name: &str| {
        let said = there.say(&json!({ "tool": "see_pictures", "with": { "note": path(name) } }));
        (said["worked"] == true, said["text"].as_str().unwrap_or_default().to_string())
    };
    assert_eq!(see(&new), (true, format!("{new}:")));
    let (worked, why) = see(&old);
    assert!(!worked && why.contains("can't be shown"), "{why}");
    assert!(there.ai("get_files", &json!({ "note": path(&new) })).contains(&format!("`{new}`")));

    // Without room for a big one, what you said goes there anyway.
    let big = pc.take("lamps", "two", Local::now());
    // It takes no room on the disk.
    fs::File::create(pc.file("lamps.pictures").join(&big)).unwrap().set_len(9_100_000_000).unwrap();
    assert_eq!(copied(&there, &pc, &[]).waiting, 0, "it isn't a note");
    let results = there.ai("read_results", &json!({ "project": "Town" }));
    assert!(results.contains(&big), "{results}");
}

#[test]
fn everyone_in_a_shared_project_has_the_pictures() {
    let Some(mut there) = There::start() else { return };
    let server = there.server();
    server.share("Town", "Lantern Town", "Bogdan").unwrap();
    let mut owner = Pc::new(server, "Town");
    owner.store.add_plan("Town", PLAN, Local::now()).unwrap();
    owner.store.add_plan("Town", "# Sea\nBranch: sea\n\n- Swim [id: swim]\n", Local::now()).unwrap();
    let first = owner.take("lamps", "one", Local::now());
    owner.round();
    let invitation = owner.following.server.invite("Town").unwrap();
    let server = Server::new(there.place("address"), &"Ana-".repeat(12)).unwrap();
    server.join(&invitation.code, "Ana").unwrap();
    let mut ana = Pc::new(server, "Town of Ana");
    ana.round();
    assert_eq!(ana.pictures("lamps", "one"), [(first.clone(), true)]);
    // Two at once both stay.
    let second = owner.take("lamps", "one", Local::now());
    let third = ana.take("lamps", "one", Local::now() + TimeDelta::seconds(1));
    owner.round();
    ana.round();
    owner.round();
    let all = [&first, &second, &third].map(|name| (name.clone(), true));
    assert_eq!((owner.pictures("lamps", "one"), ana.pictures("lamps", "one")), (all.to_vec(), all.to_vec()));

    // Deleted here, it's gone everywhere. The test doesn't use the Recycle Bin.
    fs::remove_file(owner.file("lamps.pictures").join(&first)).unwrap();
    owner.store.delete_picture("Town", "lamps", &first).unwrap();
    owner.round();
    ana.round();
    assert_eq!(ana.pictures("lamps", "one"), all[1..]);
    assert!(!ana.file("lamps.pictures").join(&first).exists());

    // An AI moves the step in the cloud, where it can't move the pictures.
    copied(&there, &owner, &["Town".into()]);
    let change = json!({ "action": "move", "id": "one", "to": "sea" });
    let said = there.ai("change_plan", &json!({ "project": "Town", "plan": "lamps", "changes": [change] }));
    owner.round();
    ana.round();
    owner.round();
    ana.round();
    assert_eq!(
        (owner.pictures("sea", "one"), ana.pictures("sea", "one")),
        (all[1..].into(), all[1..].into()),
        "{said}"
    );
    assert!(owner.pictures("lamps", "one").is_empty());
}
