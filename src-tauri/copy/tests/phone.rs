//! What you do on your iPhone, in the real server (cloud/tests/serve.ts), and how it gets to the PC.

#![allow(clippy::unwrap_used, reason = "a test may stop where it fails")]

use std::collections::HashMap;
use std::fs;

use chrono::{Local, Utc};
use dogear_copy::round::{Copying, Standing};
use dogear_notes::note::{Again, Note, Status};
use dogear_notes::settings::Settings;
use dogear_notes::store::Store;
use reqwest::blocking::{Body, Client};
use reqwest::header::{COOKIE, ORIGIN, SET_COOKIE};
use serde_json::{Value, json};

mod there;
use there::{There, picture};

/// The server's own address, as it knows it (cloud/tests/server.ts).
const AT: &str = "https://dogear.example.workers.dev";

struct IPhone {
    client: Client,
    address: String,
    key: String,
}

impl IPhone {
    /// It scans the code that the PC shows.
    fn comes_in(there: &There) -> Self {
        let link = there.server().phone_code().unwrap().link;
        let (client, address) = (Client::new(), there.place("address").to_string());
        let code = link.strip_prefix(&format!("{AT}/phone#")).unwrap();
        let asked = client.post(format!("{address}/phone/in")).header(ORIGIN, AT).json(&json!({ "code": code }));
        let answer = asked.send().unwrap();
        let key = answer.headers()[SET_COOKIE].to_str().unwrap().split(';').next().unwrap().to_string();
        Self { client, address, key }
    }

    fn send(&self, what: &str, body: impl Into<Body>) -> Value {
        let asked =
            self.client.post(format!("{}/phone/{what}", self.address)).header(ORIGIN, AT).header(COOKIE, &self.key);
        asked.body(body).send().unwrap().json().unwrap()
    }

    /// What kind of file it gets, or why there's none.
    fn file(&self, path: &str) -> String {
        let place = format!("{}/phone/file/{}?small=", self.address, path.replace(' ', "%20"));
        let answer = self.client.get(place).header(COOKIE, &self.key).send().unwrap();
        match answer.status().as_u16() {
            200 => answer.headers()["content-type"].to_str().unwrap().into(),
            other => other.to_string(),
        }
    }

    fn does(&self, what: &str, with: &Value) -> Value {
        let mut asked = json!({ "project": "Town", "what": what, "once": with.to_string().len().to_string() + what });
        asked.as_object_mut().unwrap().extend(with.as_object().unwrap().clone());
        self.send("do", asked.to_string())
    }
}

struct Pc {
    folder: tempfile::TempDir,
    store: Store,
    copying: Copying,
}

impl Pc {
    fn new(there: &There) -> Self {
        let folder = tempfile::tempdir().unwrap();
        Self { store: Store::new(folder.path().into()), folder, copying: there.copying() }
    }

    fn round(&mut self) -> Standing {
        self.copying.round(&self.store, &Settings::default(), &["Town".into()], &[], &mut |_| true).unwrap()
    }

    fn to_check(&self, text: &str) -> String {
        let note = Note {
            text: text.into(),
            status: Status::Check,
            fix: "Moved it".into(),
            fix_picture: "fix.png".into(),
            ..Note::default()
        };
        let made = self.store.create("Town", &note, Local::now()).unwrap();
        picture(&made.folder.join("fix.png"), 1);
        made.id
    }

    fn note(&self, id: &str) -> Note {
        self.store.one("Town", id).unwrap().note
    }
}

#[test]
fn what_you_say_on_your_iphone_gets_to_the_pc() {
    let Some(there) = There::start() else { return };
    let mut pc = Pc::new(&there);
    let (door, lamp) = (pc.to_check("The door is stuck"), pc.to_check("The lamp is too bright"));
    let page = "# Oil\nPage: oil\nKind: Things\n\nYou press it.";
    pc.store.put_page("Town", page, &[], Local::now()).unwrap();
    let first = pc.round();
    let phone = IPhone::comes_in(&there);
    assert_eq!(there.server().phones().unwrap().phones.len(), 1);
    assert_eq!(phone.send("look", "{}")["seen"]["pages"][0]["isNew"], true);

    let done = json!({ "done": true });
    assert_eq!(phone.does("fixed", &json!({ "id": door, "fix": "Moved it" })), done);
    let text = "It's in the flowers now";
    assert_eq!(phone.does("still-wrong", &json!({ "id": lamp, "fix": "Moved it", "text": text })), done);
    assert_eq!(phone.does("page", &json!({ "name": "oil" })), done);
    let made = phone.does("note", &json!({ "text": "The baker closes", "at": Utc::now().to_rfc3339() }));
    let id = made["id"].as_str().unwrap();
    // It only has to begin like one.
    let jpeg = [&[0xff, 0xd8, 0xff, 0xe0][..], &[7; 5000]].concat();
    let place = format!("picture?project=Town&once=p&id={}", id.replace(' ', "%20"));
    assert_eq!(phone.send(&place, jpeg.clone()), done);

    let after = pc.round();
    assert_eq!(pc.note(&door).status, Status::Fixed);
    let again = pc.note(&lamp);
    assert_eq!((again.status, again.still_wrong[0].text.as_str()), (Status::Claude, text));
    assert!(pc.store.folder("Town", &lamp).unwrap().join("fix-1.png").is_file());
    assert!(!pc.store.page("Town", "oil").unwrap().is_new);
    let note = pc.note(id);
    assert_eq!(
        (note.text.as_str(), note.picture.as_str(), note.problem.as_str()),
        ("The baker closes", "picture.jpg", "")
    );
    assert_eq!(fs::read(pc.store.folder("Town", id).unwrap().join("picture.jpg")).unwrap(), jpeg);
    assert!(!pc.folder.path().join(".from-the-cloud").exists());

    // The fixed one's picture is gone from there, and nothing that came from there or was there is sent once more.
    assert_eq!(after.used, first.used / 2 + jpeg.len() as u64);
    let have: HashMap<String, String> = there.server().have().unwrap();
    assert!(!have.keys().any(|path| path.contains(&door)), "{have:?}");
    let stamp = |name: &str| have[&format!("Town/{lamp}/{name}")].clone();
    assert_eq!(stamp("fix-1.png"), stamp("fix-1.png.small.jpg"));
    let notes = phone.send("look", "{}")["seen"]["notes"].as_array().unwrap().len();
    assert_eq!((pc.round().used, notes), (after.used, 2));

    there.server().remove_phone(1).unwrap();
    assert_eq!(phone.send("look", "{}"), json!({ "out": true }));
}

#[test]
fn an_iphone_gets_every_picture_and_video_of_a_note() {
    let Some(there) = There::start() else { return };
    let mut pc = Pc::new(&there);
    let again = Again {
        fix_picture: "fix-1.png".into(),
        fix_video: "fix-1.mp4".into(),
        picture: "picture-2.png".into(),
        clip: "clip-2.mp4".into(),
        ..Again::default()
    };
    let note = Note {
        status: Status::Check,
        picture: "picture.png".into(),
        marked_picture: "marked.png".into(),
        thumbnail: "thumbnail.jpg".into(),
        clip: "clip.mp4".into(),
        frames: vec!["frame-1.jpg".into()],
        fix_picture: "fix.png".into(),
        fix_video: "fix.mp4".into(),
        still_wrong: vec![again],
        ..Note::default()
    };
    let made = pc.store.create("Town", &note, Local::now()).unwrap();
    let file = pc.folder.path().join("made.png");
    picture(&file, 1);
    for name in note.files_to_send() {
        fs::copy(&file, made.folder.join(name)).unwrap();
    }
    pc.round();
    let phone = IPhone::comes_in(&there);
    let got: Vec<_> =
        note.files_to_send().into_iter().map(|name| (name, phone.file(&format!("Town/{}/{name}", made.id)))).collect();
    let kind = |name: &str| if name.ends_with(".mp4") { "video/mp4" } else { "image/jpeg" };
    // The app as it was when it was still wrong isn't made smaller, as no AI is shown it.
    let is_right = |(name, got): &(&str, String)| got == kind(name) || (*name == "picture-2.png" && got == "image/png");
    assert!(got.len() == 11 && got.iter().all(is_right), "{got:?}");
}

#[test]
fn a_code_waits_until_its_hidden() {
    let Some(there) = There::start() else { return };
    let server = there.server();
    assert_eq!(server.phones().unwrap().waits, None);
    let code = server.phone_code().unwrap();
    assert_eq!(server.phones().unwrap().waits.unwrap().until, code.until);
    server.hide_phone_code().unwrap();
    assert_eq!(server.phones().unwrap().waits, None);
}
