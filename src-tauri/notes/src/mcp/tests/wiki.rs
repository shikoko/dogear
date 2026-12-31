//! The pages of a wiki that an AI sends, changes and reads.

use super::*;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n...";

fn agent() -> Agent {
    let mut agent = Agent::new();
    agent.note("Town", "The door is stuck", 0.0);
    agent
}

fn page(name: &str, more: &str) -> String {
    format!("# The {name}\nPage: {name}\nKind: Places\n{more}")
}

fn send(agent: &Agent, pages: &[String]) -> (bool, String) {
    agent.call("send_pages", json!({ "project": "town", "pages": pages }))
}

fn has(said: &str, parts: &[&str]) {
    for part in parts {
        assert!(said.contains(part), "{part}\n\n{said}");
    }
}

#[test]
fn each_page_is_saved_by_itself() {
    let agent = agent();
    let well = page("well", "\n## Leads to\n- [[baker]] and [[mill]]\n");
    let (worked, said) =
        send(&agent, &[well.clone(), page("baker", "Version: one two\n"), "It rains.".into(), well.clone()]);
    assert!(worked, "{said}");
    has(
        &said,
        &[
            "3 of the 4 pages aren't saved",
            "- `baker`:\n  - Line 4: Write only the app's version",
            "- page 3:\n  - Line 1: Start with the page's title",
            "- `well`:\n  - Another page in this call",
            "- New: `well`",
            "aren't there yet: `baker`, `mill`",
        ],
    );
    let (worked, said) = send(&agent, &["It rains.".into()]);
    assert!(!worked);
    has(&said, &["The page isn't saved"]);
    let (_, said) = send(&agent, &[page("well", "Changed: It's dry\n"), page("baker", "")]);
    has(&said, &["- New: `baker`", "- Marked as changed: `well`"]);
    has(&send(&agent, &[page("well", "Changed: It's dry\n\nMore.")]).1, &["- Replaced, without a mark: `well`"]);
    has(&agent.call("send_pages", json!({ "project": "Town", "pages": [] })).1, &["no pages"]);
}

#[test]
fn a_picture_is_copied_and_goes_by_the_same_name_from_then_on() {
    let agent = agent();
    let file = agent.folder.path().join("The well.png");
    fs::write(&file, PNG).unwrap();
    let (worked, said) = send(&agent, &[page("well", &format!("Picture: {}: By day\n", file.display()))]);
    assert!(worked, "{said}");
    let (_, said) = agent.call("read_page", json!({ "project": "Town", "page": "[[well]]" }));
    let line = said.lines().find(|line| line.starts_with("Picture:")).unwrap();
    assert!(line.starts_with("Picture: the-well-") && line.ends_with(".png: By day"), "{line}");
    let (worked, said) = send(&agent, &[page("mill", &format!("{line}\n")), page("lake", "Picture: lake.png\n")]);
    assert!(worked);
    has(&said, &["- New: `mill`", "- `lake`:\n  - Line 4: The wiki has no picture called \"lake.png\""]);
    let changes = json!({ "project": "Town", "page": "well", "pictures": ["gone.png"] });
    has(&agent.call("change_page", changes).1, &["isn't changed", "- In \"Picture: gone.png\": The wiki has no"]);
}

#[test]
fn single_things_change_without_the_rest() {
    let agent = agent();
    send(&agent, &[page("well", "\nIt's deep.\n\n## Leads to\n- [[baker]]\n")]);
    let change = |with: Value| {
        let mut all = json!({ "project": "Town", "page": "well" });
        all.as_object_mut().unwrap().extend(with.as_object().unwrap().clone());
        agent.call("change_page", all)
    };
    has(&change(json!({ "version": "0.5" })).1, &["The page `well` is changed. The person sees no mark"]);
    let sections = json!([{ "action": "replace", "heading": "Leads to", "text": "- [[mill]]" }]);
    let (worked, said) = change(json!({ "changed": "It's dry", "sections": sections }));
    assert!(worked);
    has(&said, &["marked as changed", "aren't there yet: `mill`"]);
    let (_, said) = agent.call("read_page", json!({ "project": "Town", "page": "well" }));
    has(&said, &["Version: 0.5\nChanged: It's dry\n\nIt's deep.\n\n## Leads to\n- [[mill]]"]);
    for (with, why) in [
        (json!({}), "Say what's different"),
        (json!({ "version": "one two" }), "- In \"Version: one two\": Write only"),
        (json!({ "sections": [{ "action": "remove", "heading": "Leads" }] }), "no heading \"Leads\""),
        (json!({ "kind": "" }), "what kind of page"),
    ] {
        let (worked, said) = change(with);
        assert!(!worked);
        has(&said, &[why]);
    }
}

#[test]
fn the_list_has_the_links_and_the_dead_ends() {
    let agent = agent();
    has(&agent.call("list_pages", json!({ "project": "Town" })).1, &["no pages yet"]);
    let person = "# Ana\nPage: ana\nKind: People\nVersion: 0.5\n\n## Leads to\n- [[well]], [[mill]]";
    send(&agent, &[page("well", "\nSee [[ana]] and [[mill]]."), person.into(), page("old", "")]);
    let (_, said) = agent.call("remove_page", json!({ "project": "Town", "page": "old" }));
    has(&said, &["in the archive"]);
    let (_, said) = agent.call("list_pages", json!({ "project": "Town" }));
    has(
        &said,
        &[
            "has 2 pages.",
            "People:\n- `ana`: Ana, for 0.5\n\nPlaces:\n- `well`: The well\n",
            "- `mill`, from `ana`, `well`",
            "\"Leads to\": `well`.",
            "In the archive: `old`.",
        ],
    );
    let (_, said) = agent.call("list_pages", json!({ "project": "Town", "kind": "people" }));
    assert!(said.contains("`ana`: Ana") && !said.contains("`well`: The well"), "{said}");
    has(&agent.call("list_pages", json!({ "project": "Town", "kind": "Fish" })).1, &["People, Places"]);
    let (_, said) = agent.call("read_page", json!({ "project": "Town", "page": "Ana" }));
    has(&said, &["Pages that link to it: `well`.", person]);
    has(&agent.call("remove_page", json!({ "project": "Town", "page": "ana" })).1, &["still link to it", "`well`"]);
    has(&agent.call("read_page", json!({ "project": "Town", "page": "nobody" })).1, &["no page called \"nobody\""]);
}

#[test]
fn a_page_has_its_notes_and_its_plans() {
    let mut agent = agent();
    let steps = "Version: 0.4\n\n## How it goes\n- Lower the bucket [id: bucket]\n- Look into it\n";
    send(&agent, &[page("well", steps), page("mill", "")]);
    let id = agent.note("Town", "The rope is too short", 0.0).replace("Town/", "");
    agent.store.change("Town", &id, |note| note.page = "well".into()).unwrap();
    let fixed = agent.note("Town", "It's too deep", 0.0).replace("Town/", "");
    agent.store.change("Town", &fixed, |note| (note.page, note.status) = ("well".into(), Status::Fixed)).unwrap();
    let plan = agent.store.test_page("Town", "well", "0.5", Local::now()).unwrap();
    let note = Note { text: "It's empty".into(), page: "well".into(), ..Note::default() };
    agent.store.wrong_at("Town", &plan.name, "bucket", &note, Local::now()).unwrap();

    has(&agent.call("list_pages", json!({ "project": "Town" })).1, &["- `well`: The well, for 0.4, 2 notes to do\n"]);
    let (_, said) = agent.call("read_page", json!({ "project": "Town", "page": "well" }));
    has(
        &said,
        &[
            &format!("- `Town/{id}`: new, on the wiki's page `well`"),
            "  > The rope is too short\n",
            "- And 1 fixed.\n",
            &format!("- `{}` (\"The well\") for 0.5: 1 of 2 wrong, 1 not tested\n", plan.name),
            "  - Lower the bucket: \"It's empty\" (`Town/",
        ],
    );
    assert!(!said.contains("It's too deep"));

    let (_, said) = agent.call("list_notes", json!({ "project": "Town", "page": "[[well]]", "show": "all" }));
    has(&said, &["3 notes, newest first."]);
    has(&agent.call("list_notes", json!({ "page": "mill" })).1, &["There are no notes to do."]);
    let (_, said) = agent.call("read_note", json!({ "note": id }));
    has(&said, &["wiki that it belongs to:** `../pages/well.md`"]);
    let (_, said) = agent.call("read_results", json!({ "project": "Town", "plan": plan.name }));
    has(&said, &["It's about the wiki's page `well`.", "It belongs to the wiki's page `well`."]);
}

#[test]
fn a_plan_names_its_page_as_the_wiki_does() {
    let agent = agent();
    let plan = "# Water\nBranch: feature/water\nPage: a/b\n\n- Lower the bucket [id: bucket] [page: ]\n";
    let (worked, said) = agent.call("send_plan", json!({ "project": "Town", "plan": plan }));
    assert!(!worked);
    has(&said, &["own name after \"Page:\"", "own name after \"page:\""]);
}
