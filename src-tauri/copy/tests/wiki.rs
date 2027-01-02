//! The pages of a wiki, on their way through the real server (cloud/tests/serve.ts): from an AI there to this PC, and to
//! everyone in a shared project.

#![allow(clippy::unwrap_used, reason = "a test may stop where it fails")]

use std::collections::BTreeMap;
use std::fs;

use chrono::Local;
use dogear_copy::server::Server;
use dogear_copy::shared::{Following, Shares};
use dogear_notes::settings::{AppRule, Settings};
use dogear_notes::store::Store;
use dogear_notes::wiki::NewPicture;
use serde_json::json;

mod there;
use there::{There, picture, send};

fn page(name: &str, more: &str) -> String {
    format!("# The {name}\nPage: {name}\nKind: Places\n{more}\n## Leads to\n- [[ana]]\n")
}

fn store() -> (tempfile::TempDir, Store) {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::new(folder.path().join("notes"));
    fs::create_dir_all(store.root().join("Town")).unwrap();
    (folder, store)
}

#[test]
fn what_an_ai_writes_there_is_here_and_can_be_changed_there() {
    let Some(mut there) = There::start() else { return };
    let (folder, store) = store();
    let app = AppRule { exe: "Town.exe".into(), project: "Town".into() };
    let settings = Settings { apps: vec![app], ..Settings::default() };
    let mut copying = there.copying();
    let mut round = || copying.round(&store, &settings, &["Town".into()], &[], &mut |_| true).unwrap();
    round();
    let made = folder.path().join("well.png");
    picture(&made, 3);
    let name = send(&mut there, &made);
    let both = [page("well", &format!("Picture: {name}: By day\n")), page("mill", &format!("Picture: {name}\n"))];
    let said = there.ai("send_pages", &json!({ "project": "Town", "pages": both }));
    assert!(said.contains("New: `well`, `mill`") && said.contains("aren't there yet: `ana`"), "{said}");
    round();
    for page in ["well", "mill"] {
        let here = store.wiki_picture("Town", page, &name).unwrap();
        assert_eq!(fs::read(here).unwrap(), fs::read(&made).unwrap());
    }
    // The words are there, with what you've read, and the pictures aren't any more.
    let have = there.server().have().unwrap();
    let mut pages: Vec<_> = have.keys().filter(|path| path.contains("/pages/")).map(String::as_str).collect();
    pages.sort_unstable();
    assert_eq!(
        pages,
        [".seen.json", "mill.json", "mill.md", "well.json", "well.md"].map(|name| format!("Town/pages/{name}"))
    );
    // So the page can be sent again as it was read.
    store.open_page("Town", "well").unwrap();
    let read = there.ai("read_page", &json!({ "project": "Town", "page": "well" }));
    let text = read.split_once("as it was sent:\n\n").unwrap().1.replace("Kind:", "Changed: It's dry\nKind:");
    there.ai("send_pages", &json!({ "project": "Town", "pages": [text] }));
    there.ai("change_page", &json!({ "project": "Town", "page": "mill", "version": "0.5", "pictures": [] }));
    there.ai("remove_page", &json!({ "project": "Town", "page": "mill" }));
    round();
    let well = store.page("Town", "well").unwrap();
    assert_eq!((well.is_new, well.news[0].words.as_str()), (false, "It's dry"));
    assert!(store.wiki_picture("Town", "well", &name).is_some() && store.wiki_picture("Town", "mill", &name).is_none());
    let mill = store.page("Town", "mill").unwrap();
    assert_eq!((mill.archived, mill.page.version.as_str()), (true, "0.5"));
}

struct Pc {
    _folder: tempfile::TempDir,
    store: Store,
    following: Following,
    shares: Vec<Shares>,
}

impl Pc {
    fn new(server: Server) -> Self {
        let (folder, store) = store();
        let shares = vec![Shares { here: "Town".into(), there: "Town".into() }];
        Self { _folder: folder, store, following: Following::new(server), shares }
    }

    fn round(&mut self) {
        let now = self.following.round(&self.store, &self.shares, &BTreeMap::new(), &mut |_| true).unwrap();
        assert_eq!(now.projects.into_values().next().unwrap().unwrap().problem, "");
    }

    fn put(&self, name: &str, text: &str) {
        let file = self.store.root().join("made.png");
        picture(&file, 3);
        let new = [NewPicture { name: "a.png".into(), file }];
        self.store.put_page("Town", &page(name, text), &new, Local::now()).unwrap();
    }

    fn names(&self) -> Vec<String> {
        self.store.pages_of("Town").into_iter().map(|it| it.page.name).collect()
    }
}

#[test]
fn everyone_in_a_shared_project_has_the_same_pages() {
    let Some(there) = There::start() else { return };
    let mut owner = Pc::new(there.server());
    owner.put("well", "Picture: a.png: By day\n");
    owner.put("mill", "");
    there.server().share("Town", "Lantern Town", "Sam").unwrap();
    owner.round();
    let code = there.server().invite("Town").unwrap().code;
    let server = Server::new(there.place("address"), &"Ana-".repeat(12)).unwrap();
    server.join(&code, "Ana").unwrap();
    let mut ana = Pc::new(server);
    ana.round();
    assert_eq!(ana.names(), ["mill", "well"]);
    let bytes = |pc: &Pc| fs::read(pc.store.wiki_picture("Town", "well", "a.png").unwrap()).unwrap();
    assert_eq!(bytes(&ana), bytes(&owner));
    // Everyone reads for themselves.
    ana.store.open_page("Town", "well").unwrap();
    owner.put("well", "Changed: It's dry\n");
    owner.store.open_page("Town", "well").unwrap();
    owner.store.bin_page("Town", "mill").unwrap();
    owner.round();
    ana.round();
    let well = ana.store.page("Town", "well").unwrap();
    assert_eq!((ana.names().len(), well.news.len(), well.page.changed.as_str()), (1, 1, "It's dry"));
    assert!(ana.store.wiki_picture("Town", "well", "a.png").is_none());
    assert!(owner.store.page("Town", "well").unwrap().news.is_empty());
}
