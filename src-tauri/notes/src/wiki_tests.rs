use chrono::TimeZone;

use super::*;
use crate::done::Done;

fn at(minute: u32) -> DateTime<Local> {
    Local.with_ymd_and_hms(2026, 12, 31, 12, minute, 0).unwrap()
}

fn page(name: &str, more: &str) -> String {
    format!("# The {name}\nPage: {name}\nKind: Places\n{more}")
}

fn picture(folder: &Path, name: &str) -> NewPicture {
    let file = folder.join(format!("sent-{name}"));
    fs::write(&file, b"\x89PNG\r\n\x1a\n...").unwrap();
    NewPicture { name: name.into(), file }
}

#[test]
fn a_page_is_new_until_its_opened_and_changed_only_if_it_says_so() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::new(folder.path().to_path_buf());
    let put = |more: &str, minute| store.put_page("Town", &page("well", more), &[], at(minute)).unwrap();
    let now = || {
        let it = store.page("Town", "well").unwrap();
        (it.is_new, it.news.into_iter().map(|it| it.words).collect::<Vec<_>>().join("/"))
    };
    assert_eq!(put("Changed: It's deep\n", 1), Sent { is_new: true, is_news: false });
    assert_eq!(now(), (true, String::new()));
    assert!(store.open_page("Town", "well").unwrap() && !store.open_page("Town", "well").unwrap());
    // A typo is mended.
    assert_eq!(put("Changed: It's deep\n\nMore.", 2), Sent { is_new: false, is_news: false });
    assert_eq!(now(), (false, String::new()));
    assert!(put("Changed: It's dry\n", 3).is_news && put("Changed: It's full\n", 4).is_news);
    assert!(!put("", 5).is_news);
    assert_eq!(now(), (false, "It's dry/It's full".into()));
    store.open_page("Town", "well").unwrap();
    assert_eq!(now(), (false, String::new()));
    put("Changed: It's dry\n", 6);
    assert_eq!(now(), (false, "It's dry".into()));
}

#[test]
fn a_page_goes_to_the_archive_and_comes_back() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::new(folder.path().to_path_buf());
    for name in ["well", "baker"] {
        store.put_page("Town", &page(name, ""), &[], at(1)).unwrap();
    }
    store.archive_page("Town", "well", Some(at(2))).unwrap();
    let all: Vec<_> = store.pages().into_iter().map(|it| (it.page.name, it.archived)).collect();
    assert_eq!(all, [("baker".into(), false), ("well".into(), true)]);
    assert_eq!(store.page_names("Town").into_iter().collect::<Vec<_>>(), ["baker"]);
    store.put_page("Town", &page("well", ""), &[], at(3)).unwrap();
    assert!(!store.page("Town", "well").unwrap().archived);
    for (project, name) in [("Town", "gone"), ("Town", "../well"), ("..", "well"), ("Town", ".seen"), ("Town", "")] {
        assert!(store.page(project, name).is_err() && store.archive_page(project, name, None).is_err(), "{name}");
    }
}

#[test]
fn a_picture_stays_as_long_as_the_page_has_it() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::new(folder.path().join("notes"));
    let new = ["a.png", "b.png"].map(|name| picture(folder.path(), name));
    let both = "Picture: a.png: By day\nPicture: b.png: By night\n";
    store.put_page("Town", &page("well", both), &new, at(1)).unwrap();
    let there = || ["a.png", "b.png"].map(|name| store.wiki_picture("Town", "well", name).is_some());
    assert_eq!(there(), [true, true]);
    store.archive_page("Town", "well", Some(at(2))).unwrap();
    assert_eq!(there(), [true, true], "it can come back");
    store.put_page("Town", &page("well", "Picture: b.png\n"), &[], at(3)).unwrap();
    assert_eq!(there(), [false, true]);
    assert!(store.picture_of_any("Town", "b.png").is_some() && store.picture_of_any("Town", "a.png").is_none());
}

#[test]
fn the_notebook_hears_of_every_change() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::new(folder.path().to_path_buf());
    let mut before = store.stamp();
    let mut is_other = || std::mem::replace(&mut before, store.stamp()) != before;
    store.put_page("Town", &page("well", ""), &[], at(1)).unwrap();
    assert!(is_other() && !is_other());
    std::thread::sleep(std::time::Duration::from_millis(20));
    store.archive_page("Town", "well", Some(at(2))).unwrap();
    assert!(is_other());
}

#[test]
fn what_an_ai_did_in_the_cloud_is_done_here_too() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::new(folder.path().join("notes"));
    let project = || String::from("Town");
    let sent = picture(folder.path(), "abc-0-well.png");
    fs::rename(&sent.file, folder.path().join(&sent.name)).unwrap();
    let text = page("well", "Changed: It's deep\nPicture: abc-0-well.png: By day\n");
    let came = Done::Page { project: project(), text, pictures: vec![sent.name.clone()], at: at(1) };
    assert_eq!(came.files(), ["abc-0-well.png"]);
    let came: Done = serde_json::from_str(&serde_json::to_string(&came).unwrap()).unwrap();
    // It can come twice.
    for _ in 0..2 {
        store.catch_up(&came, folder.path()).unwrap();
    }
    assert!(store.wiki_picture("Town", "well", &sent.name).is_some());
    store.open_page("Town", "well").unwrap();
    let change = serde_json::from_str(r#"{ "version": "0.5", "changed": "It's dry" }"#).unwrap();
    let (page, pictures) = (String::from("well"), Vec::new());
    store
        .catch_up(&Done::PageChanged { project: project(), page, change, pictures, at: at(2) }, folder.path())
        .unwrap();
    let now = store.page("Town", "well").unwrap();
    assert_eq!((now.page.version.as_str(), now.news.len(), now.page.pictures.len()), ("0.5", 1, 1));
    store.catch_up(&Done::PageRemoved { project: project(), page: "well".into(), at: at(3) }, folder.path()).unwrap();
    store.catch_up(&Done::PageRemoved { project: project(), page: "gone".into(), at: at(3) }, folder.path()).unwrap();
    assert!(store.page("Town", "well").unwrap().archived);
}
