//! The branch and the version that a fix was marked with, as an agent sees them afterwards.

use super::*;

fn fixed(name: &str) -> Value {
    json!({ "note": name, "fix": "Moved the bench.", "why_no_after": "It's a sound." })
}

/// What a list says about one note, from its name to the next one's.
fn about(list: &str, name: &str) -> String {
    let (_, about) = list.split_once(&format!("- `{name}`: ")).unwrap_or_else(|| panic!("{name}\n\n{list}"));
    about.split("\n\n").next().unwrap().to_string()
}

#[test]
fn the_list_shows_which_notes_still_have_an_old_branch_or_version() {
    let mut agent = Agent::new();
    let names: Vec<_> = (0..5).map(|at| agent.note("Town", &format!("Number {at}"), 0.0)).collect();
    let mark = |at: usize, branch: &str, version: &str| {
        let with = json!({ "notes": [fixed(&names[at])], "branch": branch, "version": version });
        let (worked, said) = agent.call("ready_to_check", with);
        assert!(worked, "{said}");
    };
    mark(0, "fix/bench", "0.4.11");
    mark(1, "fix/bench", "");
    mark(2, "", "0.4.12");
    mark(3, "", "");
    let list = |show: &str| agent.call("list_notes", json!({ "show": show })).1;
    let all = list("to_check");
    assert!(
        about(&all, &names[0]).ends_with("\n  > Number 0\n  Its fix: branch `fix/bench`, version `0.4.11`"),
        "{all}"
    );
    assert!(about(&all, &names[1]).ends_with("\n  Its fix: branch `fix/bench`"), "{all}");
    assert!(about(&all, &names[2]).ends_with("\n  Its fix: version `0.4.12`"), "{all}");
    assert!(about(&all, &names[3]).ends_with("\n  > Number 3"), "{all}");
    let to_do = list("to_do");
    assert!(about(&to_do, &names[4]).ends_with("\n  > Number 4") && !to_do.contains("Its fix"), "{to_do}");

    // Marked again after a merge, it has the new ones.
    mark(0, "develop", "0.4.12");
    let all = list("to_check");
    assert!(about(&all, &names[0]).ends_with("\n  Its fix: branch `develop`, version `0.4.12`"), "{all}");
    assert!(!all.contains("0.4.11"), "{all}");
    agent.store.close("Town", names[0].split_once('/').unwrap().1).unwrap();
    assert!(about(&list("fixed"), &names[0]).ends_with("\n  Its fix: branch `develop`, version `0.4.12`"));
}

#[test]
fn a_note_has_the_branch_and_the_version_of_its_fix() {
    let mut agent = Agent::new();
    let name = agent.note("Town", "The bench blocks the door", 0.0);
    let id = name.split_once('/').unwrap().1;
    let read = || agent.call("read_note", json!({ "note": name })).1;
    let marked = "> Moved the bench.\n\nIt's on the git branch `fix/bench`.\n\nIt's in version `0.4.11`.\n\n";
    assert!(!read().contains("git branch `"));
    let with = json!({ "notes": [fixed(&name)], "branch": "fix/bench", "version": "0.4.11" });
    assert!(agent.call("ready_to_check", with.clone()).0);
    let page = read();
    assert!(page.contains(&format!("they were told was changed:\n\n{marked}If any of that isn't right")), "{page}");

    // It came back: that fix is one that didn't do it, and the note has none now.
    agent.store.send_back("Town", id, "Now it's in the wall").unwrap();
    let page = read();
    assert!(page.contains(&format!("## Still wrong after this fix\n\nThe fix:\n\n{marked}")), "{page}");
    assert_eq!(page.matches("`fix/bench`").count(), 1, "{page}");
    let (_, list) = agent.call("list_notes", json!({}));
    assert!(about(&list, &name).ends_with("Still wrong: > Now it's in the wall"), "{list}");

    assert!(agent.call("ready_to_check", json!({ "notes": [fixed(&name)], "version": "0.4.12" })).0);
    agent.store.close("Town", id).unwrap();
    let page = read();
    assert!(page.ends_with("The fix:\n\n> Moved the bench.\n\nIt's in version `0.4.12`.\n\n"), "{page}");
}

#[test]
fn an_older_note_and_one_nobody_answered_still_read() {
    let mut agent = Agent::new();
    let (old, closed) = (agent.note("Town", "Too dark", 0.0), agent.note("Town", "Too bright", 0.0));
    let file = agent.store.folder("Town", old.split_once('/').unwrap().1).unwrap().join("note.json");
    fs::write(file, r#"{ "text": "Too dark", "status": "check", "fix": "Added a lamp." }"#).unwrap();
    let (worked, page) = agent.call("read_note", json!({ "note": old }));
    assert!(worked && page.contains("> Added a lamp.\n\nIf any of that isn't right any more"), "{page}");
    agent.store.close("Town", closed.split_once('/').unwrap().1).unwrap();
    let (worked, page) = agent.call("read_note", json!({ "note": closed }));
    assert!(worked && page.ends_with("There's nothing left to do.\n"), "{page}");
    assert!(!agent.call("list_notes", json!({ "show": "all" })).1.contains("Its fix"));
}
