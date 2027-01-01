//! Test cases on their way through the real server (cloud/tests/serve.ts): from an AI there to this PC, with how they went
//! back to it, and to everyone in a shared project.

#![allow(clippy::unwrap_used, reason = "a test may stop where it fails")]

use std::collections::BTreeMap;
use std::fs;

use chrono::{Local, TimeDelta};
use dogear_copy::server::Server;
use dogear_copy::shared::{Following, Shares};
use dogear_notes::case_labels::CaseLabels;
use dogear_notes::case_results::State;
use dogear_notes::plan_answers::Verdict;
use dogear_notes::settings::{AppRule, Settings};
use dogear_notes::store::Store;
use serde_json::json;

mod there;
use there::There;

fn case(name: &str, sort: &str) -> String {
    format!(
        "# The {name}\nCase: {name}\nType: {sort}\nPart: Shops\n\n- Look at it [id: look]\n  \
         Check: `count {name}`: 2\n- Use it [id: use]\n"
    )
}

fn store() -> (tempfile::TempDir, Store) {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::new(folder.path().join("notes"));
    fs::create_dir_all(store.root().join("Town")).unwrap();
    (folder, store)
}

/// Goes through it as the person does, and says what was wrong with the last step, if anything was. A plan's name has the
/// second it was made in, so two people have to begin `later`.
fn test(store: &Store, name: &str, version: &str, wrong: Option<&str>, later: i64) {
    let now = Local::now() + TimeDelta::seconds(later);
    let set = store.test_cases("Town", &[name.into()], version, now).unwrap();
    let (verdict, text) = wrong.map_or((Verdict::Done, ""), |text| (Verdict::Wrong, text));
    let [look, last] = ["look", "use"].map(|step| format!("{name}/{step}"));
    let check = (look.as_str(), format!("count {name}"), "2");
    store.keep_checked("Town", &set.name, (check.0, &check.1, check.2), "3", Local::now()).unwrap();
    store.answer_step("Town", &set.name, &look, Some((Verdict::Done, "")), true).unwrap();
    store.answer_step("Town", &set.name, &last, Some((verdict, text)), true).unwrap();
}

#[test]
fn what_an_ai_writes_there_is_tested_here_and_read_there() {
    let Some(mut there) = There::start() else { return };
    let (_folder, store) = store();
    let app = AppRule { exe: "Town.exe".into(), project: "Town".into() };
    let settings = Settings { apps: vec![app], ..Settings::default() };
    let mut copying = there.copying();
    let mut round = || copying.round(&store, &settings, &["Town".into()], &[], &mut |_| true).unwrap();
    round();
    let both = [json!({ "text": case("bell", "Quest") }), json!({ "text": case("well", "Look") })];
    let new = json!({ "project": "Town", "cases": both, "new_types": ["Quest", "Look"], "new_parts": ["Shops"] });
    there.ai("send_cases", &new);
    round();
    let names: Vec<_> = store.cases_of("Town").into_iter().map(|it| it.name).collect();
    assert_eq!(names, ["bell", "well"]);
    // What you chose stays, whatever it says there.
    let yours = CaseLabels { sort: Some("Movement".into()), ..CaseLabels::default() };
    store.label_case("Town", "bell", &yours).unwrap();
    test(&store, "bell", "0.5.1", None, 0);
    test(&store, "well", "0.5.1", Some("The rope is gone"), 0);
    round();
    let list = there.ai("list_cases", &json!({ "project": "Town" }));
    assert!(list.contains("passed, last worked in 0.5.1") && list.contains("failed in 0.5.1"), "{list}");
    let well = there.ai("read_case", &json!({ "project": "Town", "case": "well" }));
    assert!(well.contains("The rope is gone"), "{well}");
    let plan = store.plans().into_iter().find(|plan| plan.plan.title == "The well").unwrap().name;
    let results = there.ai("read_results", &json!({ "project": "Town", "plan": plan }));
    assert!(results.contains("`count well` said 3, and it should say 2"), "{results}");
    let labels = json!([{ "case": "bell", "type": "Look", "about": "Ana" }]);
    there.ai("label_cases", &json!({ "project": "Town", "cases": labels }));
    there.ai("test_again", &json!({ "project": "Town", "cases": ["bell"], "why": "It rings louder" }));
    there.ai("remove_case", &json!({ "project": "Town", "case": "well" }));
    round();
    let bell = store.case("Town", "bell").unwrap();
    assert_eq!((bell.about.sort.as_str(), bell.about.who.as_str()), ("Movement", "Ana"));
    assert_eq!((bell.state, bell.why.as_str(), bell.results.len()), (State::Again, "It rings louder", 1));
    let well = store.case("Town", "well").unwrap();
    assert!(well.archived && well.results.len() == 1);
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
}

#[test]
fn everyone_in_a_shared_project_adds_to_the_same_history() {
    let Some(there) = There::start() else { return };
    let mut owner = Pc::new(there.server());
    for name in ["bell", "well"] {
        owner.store.put_case("Town", &case(name, "Quest"), None, Local::now()).unwrap();
    }
    there.server().share("Town", "Lantern Town", "Sam").unwrap();
    owner.round();
    let code = there.server().invite("Town").unwrap().code;
    let server = Server::new(there.place("address"), &"Ana-".repeat(12)).unwrap();
    server.join(&code, "Ana").unwrap();
    let mut ana = Pc::new(server);
    ana.round();
    assert_eq!(ana.store.cases_of("Town").len(), 2);
    // Both at the same time, before either knows of the other.
    test(&owner.store, "bell", "0.5.1", None, 0);
    test(&ana.store, "bell", "0.5.2", Some("It's too quiet"), 1);
    owner.round();
    ana.round();
    owner.round();
    owner.store.bin_case("Town", "well").unwrap();
    owner.round();
    ana.round();
    for pc in [&owner, &ana] {
        let all = pc.store.cases_of("Town");
        let [bell] = all.as_slice() else { panic!("{all:?}") };
        let mut versions: Vec<_> = bell.results.iter().map(|it| it.version.as_str()).collect();
        versions.sort_unstable();
        assert_eq!(versions, ["0.5.1", "0.5.2"]);
        assert_eq!(bell.state, State::Failed);
    }
}
