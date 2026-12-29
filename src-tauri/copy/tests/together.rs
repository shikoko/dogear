//! Several PCs and an AI that work on one project, through the real server (cloud/tests/serve.ts).

#![allow(clippy::unwrap_used, reason = "a test may stop where it fails")]

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use chrono::Local;
use dogear_copy::server::Server;
use dogear_copy::shared::{Following, Now, OfProject, Shares};
use dogear_notes::films::{FilmAnswer, NewFilm};
use dogear_notes::note::{Note, Status};
use dogear_notes::plan_answers::Verdict;
use dogear_notes::runs::{Run, State};
use dogear_notes::settings::Settings;
use dogear_notes::store::Store;
use serde_json::{Value, json};

mod there;
use there::{There, picture, send};

const PLAN: &str = "# Lamps\nBranch: lamps\n\n- [ ] One\n- [ ] Two\n  Run: npm run build\n";

/// One person's PC.
struct Pc {
    folder: tempfile::TempDir,
    store: Store,
    following: Following,
    shares: Vec<Shares>,
}

impl Pc {
    fn new(server: Server, here: &str) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().join("notes"));
        let shares = vec![Shares { here: here.into(), there: "Town".into() }];
        Self { folder, store, following: Following::new(server), shares }
    }

    /// Shares Town from this one, whose cloud copy it is.
    fn owner(there: &There) -> Self {
        let server = there.server();
        server.share("Town", "Lantern Town", "Bogdan").unwrap();
        Self::new(server, "Town")
    }

    /// Someone who joins. Their folder has another name.
    fn joins(there: &There, owner: &Self, name: &str) -> Self {
        let invitation = owner.server().invite("Town").unwrap();
        let server = Server::new(there.place("address"), &format!("{name}-").repeat(12)).unwrap();
        assert_eq!(server.about(&invitation.code).unwrap().name, "Lantern Town");
        assert_eq!(server.join(&invitation.code, name).unwrap().project, "Town");
        Self::new(server, &format!("Town of {name}"))
    }

    fn server(&self) -> &Server {
        &self.following.server
    }

    fn here(&self) -> &str {
        &self.shares[0].here
    }

    fn look(&mut self) -> Now {
        self.following.round(&self.store, &self.shares, &BTreeMap::new(), &mut |_| true).unwrap()
    }

    fn round(&mut self) -> OfProject {
        self.look().projects.into_values().next().unwrap().unwrap()
    }

    /// The last number of a change that's done here.
    fn seen(&self) -> u64 {
        let text = fs::read(self.store.root().join(".shared").join(self.here()).join("seen.json")).unwrap();
        serde_json::from_slice::<Value>(&text).unwrap()["number"].as_u64().unwrap()
    }

    fn note(&self, text: &str) -> String {
        let note = Note {
            text: text.into(),
            at: Local::now().to_rfc3339(),
            picture: "picture.png".into(),
            thumbnail: "small.jpg".into(),
            clip: "clip.mp4".into(),
            frames: vec!["frames/01.jpg".into()],
            ..Note::default()
        };
        let made = self.store.create(self.here(), &note, Local::now()).unwrap();
        picture(&made.folder.join("picture.png"), 1);
        fs::create_dir(made.folder.join("frames")).unwrap();
        for name in ["small.jpg", "clip.mp4", "frames/01.jpg"] {
            fs::write(made.folder.join(name), format!("{name} of {text}")).unwrap();
        }
        made.id
    }

    fn read(&self, id: &str) -> Note {
        self.store.one(self.here(), id).unwrap().note
    }

    fn file(&self, path: &str) -> PathBuf {
        self.store.root().join(self.here()).join(path)
    }

    fn bytes(&self, path: &str) -> Vec<u8> {
        fs::read(self.file(path)).unwrap_or_default()
    }

    fn answer(&self, key: &str, verdict: Verdict, text: &str) {
        self.store.answer_step(self.here(), "lamps", key, Some((verdict, text)), true).unwrap();
    }

    fn answers(&self) -> Vec<(String, Verdict)> {
        let plan = self.store.plan(self.here(), "lamps").unwrap();
        plan.answers.into_iter().map(|(key, answer)| (key, answer.verdict)).collect()
    }
}

/// An AI is let in to the projects that the owner's Dogear says there are.
fn let_in(there: &There, owner: &Pc) {
    let town = [String::from("Town")];
    let mut copying = there.copying();
    copying.round(&owner.store, &Settings::default(), &town, &town, &mut |_| true).unwrap();
}

#[test]
fn everyone_has_the_same_whoever_changed_it() {
    let Some(there) = There::start() else { return };
    let mut owner = Pc::owner(&there);
    let door = owner.note("The door is stuck");
    let fixed = owner.note("It was dark");
    owner.store.close("Town", &fixed).unwrap();
    owner.store.add_plan("Town", PLAN, Local::now()).unwrap();
    owner.answer("one", Verdict::Done, "");
    owner.round();

    let mut ana = Pc::joins(&there, &owner, "Ana");
    let of = ana.round();
    assert_eq!((of.name.as_str(), of.members.len(), of.problem.as_str()), ("Lantern Town", 2, ""));
    for name in ["note.json", "picture.png", "small.jpg", "clip.mp4", "frames/01.jpg"] {
        let path = format!("{door}/{name}");
        assert!(!owner.bytes(&path).is_empty() && owner.bytes(&path) == ana.bytes(&path), "{name}");
    }
    assert!(
        ana.file(&format!("{door}/note.md")).is_file() && !ana.file(&format!("{door}/picture.png.small.jpg")).exists()
    );
    // The words of a fixed note are there too, and its files are only where they were.
    assert_eq!((ana.read(&fixed).status, ana.file(&format!("{fixed}/clip.mp4")).exists()), (Status::Fixed, false));
    assert!(owner.file(&format!("{fixed}/clip.mp4")).exists());
    assert_eq!(ana.answers(), [("one".to_string(), Verdict::Done)]);

    ana.store.close(ana.here(), &door).unwrap();
    ana.answer("two", Verdict::Wrong, "Too dark");
    let own = ana.note("From Ana");
    ana.round();
    owner.round();
    assert_eq!((owner.read(&door).status, owner.read(&own).text.as_str()), (Status::Fixed, "From Ana"));
    assert_eq!(owner.answers().len(), 2);
    assert!(owner.file(&format!("{door}/clip.mp4")).exists(), "it can still be checked again");

    // Back to be checked, so its files are there again for a third one.
    owner.store.check_again("Town", &door).unwrap();
    owner.round();
    ana.round();
    assert_eq!(ana.read(&door).status, Status::Check);
    let mut tom = Pc::joins(&there, &owner, "Tom");
    let left = &mut Vec::new();
    let following = &mut tom.following;
    let count = &mut |notes| {
        left.push(notes);
        true
    };
    following.round(&tom.store, &tom.shares, &BTreeMap::new(), count).unwrap();
    assert_eq!((left.first(), left.last()), (Some(&3), Some(&0)));
    assert_eq!(tom.bytes(&format!("{door}/clip.mp4")), owner.bytes(&format!("{door}/clip.mp4")));
}

#[test]
fn changes_from_two_pcs_at_once_both_stay() {
    let Some(there) = There::start() else { return };
    let mut owner = Pc::owner(&there);
    let door = owner.note("The door is stuck");
    owner.store.add_plan("Town", PLAN, Local::now()).unwrap();
    owner.round();
    let mut ana = Pc::joins(&there, &owner, "Ana");
    ana.round();

    owner.store.add("Town", &door, "From Bogdan", Local::now()).unwrap();
    ana.store.add(ana.here(), &door, "From Ana", Local::now()).unwrap();
    let plan = |pc: &Pc, from: &str, to: &str| {
        let file = pc.file("plans/lamps.md");
        fs::write(&file, fs::read_to_string(&file).unwrap().replace(from, to)).unwrap();
    };
    plan(&owner, "# Lamps", "# The lamps");
    plan(&ana, "npm run build", "npm run make");
    owner.answer("one", Verdict::Done, "");
    ana.answer("two", Verdict::Done, "");
    owner.round();
    ana.round();
    owner.round();
    for pc in [&owner, &ana] {
        let added: Vec<_> = pc.read(&door).added.into_iter().map(|it| it.text).collect();
        assert_eq!(added, ["From Bogdan", "From Ana"]);
        assert_eq!(pc.answers().len(), 2);
    }
    let words = String::from_utf8(owner.bytes("plans/lamps.md")).unwrap();
    assert!(words.contains("# The lamps") && words.contains("npm run make"), "{words}");
    assert_eq!(owner.bytes("plans/lamps.md"), ana.bytes("plans/lamps.md"));
    // Nothing goes back and forth from here on.
    ana.round();
    let numbers = [&owner, &ana].map(Pc::seen);
    ana.round();
    owner.round();
    assert_eq!([&owner, &ana].map(Pc::seen), numbers);
}

#[test]
fn answers_wait_while_somebody_else_is_on_the_plan() {
    let Some(there) = There::start() else { return };
    let mut owner = Pc::owner(&there);
    owner.store.add_plan("Town", PLAN, Local::now()).unwrap();
    owner.round();
    let mut ana = Pc::joins(&there, &owner, "Ana");
    ana.round();
    assert_eq!(ana.server().start("Town", "lamps", None).unwrap().person, 2);
    owner.store.go_to_step("Town", "lamps", "two").unwrap();
    assert!(owner.round().locked.is_empty(), "looking is all right");
    owner.answer("two", Verdict::Done, "");
    ana.answer("one", Verdict::Wrong, "Dark");
    let run =
        Run { step: "two".into(), command: "npm run build".into(), at: Local::now().to_rfc3339(), ..Run::default() };
    let (run, _) = ana.store.start_run(ana.here(), "lamps", run).unwrap();
    ana.store.end_run(ana.here(), "lamps", &Run { state: State::Worked, ..run }).unwrap();
    ana.round();
    let of = owner.round();
    assert_eq!((of.locked, of.locks[0].person), (vec!["lamps".to_string()], 2));
    // Both are here, and only Ana's are there.
    assert_eq!((owner.answers().len(), ana.answers().len()), (2, 1));
    let runs = owner.store.runs("Town", "lamps");
    assert_eq!((runs.len(), runs[0].state), (1, State::Worked));
    assert!(runs[0].words.contains("worked"), "{}", runs[0].words);

    ana.server().hand_back("Town", "lamps").unwrap();
    assert!(owner.round().locked.is_empty());
    ana.round();
    assert_eq!(ana.answers(), owner.answers());
}

#[test]
fn what_an_ai_does_there_comes_to_everyone() {
    let Some(mut there) = There::start() else { return };
    let mut owner = Pc::owner(&there);
    let door = owner.note("The door is stuck");
    owner.round();
    let_in(&there, &owner);
    let mut ana = Pc::joins(&there, &owner, "Ana");
    ana.round();
    assert!(there.ai("read_note", &json!({ "note": format!("Town/{door}") })).contains("The door is stuck"));
    let after = ana.folder.path().join("after.png");
    picture(&after, 2);
    let name = send(&mut there, &after);
    let answer = json!({ "note": format!("Town/{door}"), "fix": "Oiled it", "after_picture": name, "why_no_after": "It's quick" });
    there.ai("ready_to_check", &json!({ "notes": [answer] }));
    there.ai("send_plan", &json!({ "project": "Town", "plan": PLAN }));
    for pc in [&mut owner, &mut ana] {
        pc.round();
        let note = pc.read(&door);
        assert_eq!((note.status, note.fix.as_str()), (Status::Check, "Oiled it"));
        assert_eq!(pc.bytes(&format!("{door}/{}", note.fix_picture)), fs::read(&after).unwrap());
        assert_eq!(pc.store.plans().len(), 1);
    }
    // It didn't help, and the picture of it has another name then.
    ana.store.send_back(ana.here(), &door, "Still stuck").unwrap();
    ana.round();
    owner.round();
    let note = owner.read(&door);
    assert_eq!((note.status, note.still_wrong[0].fix_picture.as_str()), (Status::Claude, "fix-1.png"));
    assert!(owner.file(&format!("{door}/fix-1.png")).exists() && !owner.file(&format!("{door}/fix.png")).exists());
    assert!(there.ai("list_notes", &json!({})).contains("The door is stuck"));
    ana.store.close(ana.here(), &door).unwrap();
    ana.round();
    assert!(!there.ai("list_notes", &json!({})).contains("The door is stuck"));
}

#[test]
fn a_film_comes_with_its_video() {
    let Some(there) = There::start() else { return };
    let mut owner = Pc::owner(&there);
    let mut ana = Pc::joins(&there, &owner, "Ana");
    let video = owner.folder.path().join("dog.webm");
    fs::write(&video, b"\x1a\x45\xdf\xa3 a made-up video").unwrap();
    let film = NewFilm {
        title: "A dog".into(),
        look: "Its paws".into(),
        video: video.display().to_string(),
        ..NewFilm::default()
    };
    let sent = owner.store.add_film("Town", film, Local::now()).unwrap().film;
    owner.round();
    ana.round();
    let here = ana.store.film(ana.here(), &sent.name).unwrap();
    assert_eq!(here.film, sent.film);
    assert_eq!(fs::read(here.folder.join(&here.film.versions[0].file)).unwrap(), fs::read(&video).unwrap());
    ana.store.answer_film(ana.here(), &sent.name, 1, Some(FilmAnswer::Right)).unwrap();
    ana.round();
    owner.round();
    assert!(owner.store.film("Town", &sent.name).unwrap().answer().is_some());
}

#[test]
fn a_folder_or_a_file_thats_missing_comes_back() {
    let Some(there) = There::start() else { return };
    let mut owner = Pc::owner(&there);
    let door = owner.note("The door is stuck");
    let lamp = owner.note("The lamp is off");
    owner.round();
    let mut ana = Pc::joins(&there, &owner, "Ana");
    ana.round();
    fs::remove_file(ana.file(&format!("{door}/clip.mp4"))).unwrap();
    ana.round();
    assert_eq!(ana.bytes(&format!("{door}/clip.mp4")), owner.bytes(&format!("{door}/clip.mp4")));
    // The whole folder is never deleted for everyone.
    fs::remove_dir_all(ana.file("")).unwrap();
    ana.round();
    assert_eq!(ana.store.list().len(), 2);
    assert_eq!(ana.bytes(&format!("{lamp}/picture.png")), owner.bytes(&format!("{lamp}/picture.png")));
    // A single note is.
    fs::remove_dir_all(ana.file(&lamp)).unwrap();
    ana.round();
    let code = owner.server().invite("Town").unwrap().code;
    assert_eq!(there.server().about(&code).unwrap().notes, 1);
    // Whoever is invited sees the picture of the one that's left.
    let seen = ana.store.root().join(".invitation");
    assert!(there.server().picture(&code, &seen).unwrap());
    assert_eq!(fs::read(&seen).unwrap(), owner.bytes(&format!("{door}/picture.png")));
}

#[test]
fn someone_who_isnt_in_it_any_more_keeps_what_they_have() {
    let Some(there) = There::start() else { return };
    let mut owner = Pc::owner(&there);
    owner.note("The door is stuck");
    owner.round();
    let mut ana = Pc::joins(&there, &owner, "Ana");
    ana.round();
    let pcs = BTreeMap::from([(ana.here().to_string(), json!({ "folder": "D:\\Town" }))]);
    ana.following.round(&ana.store, &ana.shares, &pcs, &mut |_| true).unwrap();
    let members = owner.round().members;
    assert_eq!((&members[0].pc, &members[1].pc["folder"]), (&Value::Null, &json!("D:\\Town")));
    owner.server().remove("Town", 2).unwrap();
    ana.note("Only here");
    assert_eq!(ana.look().projects.into_values().collect::<Vec<_>>(), [None]);
    assert_eq!(ana.store.list().len(), 2);
    Following::forget(ana.store.root(), ana.here()).unwrap();
    assert!(!ana.store.root().join(".shared").join(ana.here()).exists());
    owner.round();
    assert_eq!(owner.store.list().len(), 1);
}

#[test]
fn what_only_a_newer_dogear_understands_stays_there() {
    let Some(there) = There::start() else { return };
    let mut owner = Pc::owner(&there);
    let door = owner.note("The door is stuck");
    owner.round();
    let ask = |what: &str, with: &Value| -> Value {
        let address = format!("{}/shared/{what}", there.place("address"));
        let client = reqwest::blocking::Client::new();
        client.post(address).bearer_auth(there.place("secret")).json(with).send().unwrap().json().unwrap()
    };
    let news = || ask("news", &json!({ "since": { "Town": 0 }, "pc": {} }))["projects"]["Town"]["changed"].clone();
    let there_is = |path: &str| {
        let all = news();
        let one = all.as_array().unwrap().iter().find(|it| it["path"] == path).cloned();
        one.filter(|it| it["text"].is_string() || it["size"].is_u64()).unwrap_or_default()
    };
    let words = format!("Town/{door}/note.json");
    let note = |status: &str| json!({ "text": "Changed", "status": status, "fixPicture": "fix.png" }).to_string();
    let room = ask("room", &json!({ "project": "Town", "sizes": [5] }))[0].clone();
    let sent = reqwest::blocking::Client::new().put(room["link"].as_str().unwrap()).body("a fix").send().unwrap();
    assert!(sent.status().is_success());
    let set = json!([
        { "path": words, "was": there_is(&words)["number"], "text": note("later") },
        { "path": "Town/other/note.json", "was": 0, "text": note("later") },
        { "path": format!("Town/{door}/fix.png"), "was": 0, "key": room["key"] },
        { "path": format!("Town/plans/{}.md", "lamps"), "was": 0, "text": PLAN },
        { "path": "Town/plans/lamps.later/1.md", "was": 0, "text": "New" },
    ]);
    assert!(ask("change", &json!({ "project": "Town", "set": set, "gone": [] }))["numbers"].is_object());
    owner.round();
    owner.store.add("Town", &door, "From here", Local::now()).unwrap();
    assert_eq!(owner.round().problem, "");
    assert_eq!((owner.read(&door).text.as_str(), owner.store.list().len()), ("The door is stuck", 1));
    assert_eq!(owner.store.plans().len(), 1, "the rest is taken");
    assert_eq!(there_is(&words)["text"], note("later"));
    for path in [format!("Town/{door}/fix.png"), "Town/other/note.json".into(), "Town/plans/lamps.later/1.md".into()] {
        assert!(there_is(&path).is_object(), "{path}");
    }
}

#[test]
fn a_project_with_nothing_in_it_yet_stops_nothing() {
    let Some(there) = There::start() else { return };
    let mut owner = Pc::owner(&there);
    owner.server().share("Diary", "", "Bogdan").unwrap();
    owner.shares.insert(0, Shares { here: "Diary".into(), there: "Diary".into() });
    owner.store.add_plan("Town", PLAN, Local::now()).unwrap();
    let now = owner.look();
    assert_eq!((now.projects.len(), now.projects["Diary"].as_ref().unwrap().name.as_str()), (2, "Diary"));
    assert_eq!(owner.server().about(&owner.server().invite("Town").unwrap().code).unwrap().plans, 1);
}
