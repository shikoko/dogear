use super::*;
use crate::plan::read;
use crate::plan_check;

fn closed(name: &str, program: &str) -> Need {
    Need { kind: Kind::Closed, name: name.into(), program: program.into() }
}

fn about(kind: Kind, name: &str) -> Need {
    Need { kind, name: name.into(), program: String::new() }
}

#[test]
fn three_things_can_be_needed() {
    for (words, need) in [
        ("closed UnrealEditor.exe", closed("UnrealEditor", "UnrealEditor.exe")),
        ("Closed: Unreal (UnrealEditor.exe).", closed("Unreal", "UnrealEditor.exe")),
        ("closed the town's own editor (`Town Editor.EXE`)", closed("the town's own editor", "Town Editor.EXE")),
        ("branch feature/rain", about(Kind::Branch, "feature/rain")),
        ("branch `feature/rain`", about(Kind::Branch, "feature/rain")),
        ("commit 3F9C2B7", about(Kind::Commit, "3f9c2b7")),
    ] {
        assert_eq!(need_in(words), Some(need), "{words}");
    }
}

#[test]
fn what_dogear_cant_look_at_is_a_mistake() {
    for words in [
        "Unreal closed",
        "closed Unreal",
        "closed .exe",
        "closed é",
        "closed C:\\Town\\Town.exe",
        "closed A.exe, B.exe",
        "closed",
        "branch",
        "branch feature/rain and develop",
        "commit 3f9c2b",
        "commit the-last-one",
        "the moon is full",
    ] {
        assert_eq!(need_in(words), None, "{words}");
        assert!(mistake(words).is_some_and(|it| it.starts_with("Dogear can look at three things.")), "{words}");
    }
    assert_eq!(mistake("branch feature/rain [again: brighter]"), None);
}

/// The step's commands, each with the names of what it needs.
fn needed(text: &str) -> Vec<(String, Vec<String>)> {
    let plan = read(text);
    let step = plan.steps().next().unwrap();
    let names = |command: &String| before(step, command).map(|need| need.name.clone()).collect();
    crate::runs::commands(step).map(|command| (command.clone(), names(command))).collect()
}

#[test]
fn a_command_needs_what_is_above_it() {
    let text = "- Pull and build [id: build]\n  Run: git pull\n  Needs: closed Unreal (UnrealEditor.exe)\n  Needs: commit 3f9c2b7\n  \
                Do: Build it\n  Run: build.bat\n  Run: pack.bat";
    let both = vec!["Unreal".to_string(), "3f9c2b7".to_string()];
    let all = [("git pull", Vec::new()), ("build.bat", both.clone()), ("pack.bat", both)];
    assert_eq!(needed(text), all.map(|(command, needs)| (command.to_string(), needs)));
    // The same command twice: nothing that's written above one of them is passed over.
    let twice = needed("- Build\n  Run: build.bat\n  Needs: branch main\n  Run: build.bat");
    assert!(twice.iter().all(|(_, needs)| *needs == ["main"]), "{twice:?}");
}

#[test]
fn a_step_keeps_its_key_and_its_words() {
    let plan = read("- Build the town\n  Needs: closed Town.exe\n  goes on\n  Run: build.bat");
    let step = plan.steps().next().unwrap();
    assert_eq!((step.key.as_str(), step.text.as_str()), ("build the town", "Build the town"));
    assert!(step.commands.is_empty() && step.parts[0].commands.is_empty());
    assert_eq!((step.parts[1].what, step.parts[1].text.as_str()), (What::Do, "goes on"));
    // What can't be read is still shown.
    let plan = read("- Build\n  Needs: a full moon\n  Run: build.bat");
    let part = &plan.steps().next().unwrap().parts[0];
    assert_eq!((part.what, part.text.as_str(), &part.need), (What::Needs, "a full moon", &None));
}

#[test]
fn every_mistake_has_its_line() {
    let text = "- Build\n  Needs: closed Unreal\n  Run: build.bat\n- Walk [note: a, b]\n  Needs: branch main\n- Look\n  Needs: branch main\n  \
                and wait\n  Run: a.bat\n- Pack\n  Needs:\n  Run: pack.bat\n- Good\n  Needs: closed `Town.exe`\n  Run: b.bat";
    let found: Vec<_> = plan_check::mistakes(text).into_iter().map(|it| (it.line, it.words)).collect();
    assert_eq!(found.iter().map(|(line, _)| *line).collect::<Vec<_>>(), [2, 4, 8, 11], "{found:#?}");
    assert!(found[1].1.contains("no `Run:` after it"));
    assert!(found[2].1.starts_with("All of it goes on the line with \"Needs:\""));
}

fn code(branch: &str, commit: &str) -> Result<CheckedOut, String> {
    Ok(CheckedOut { branch: branch.into(), commit: commit.into() })
}

#[test]
fn it_says_whats_so_in_plain_words() {
    let unreal = closed("Unreal", "UnrealEditor.exe");
    let look = |need: &Need, open: Result<bool, String>, code: Result<CheckedOut, String>| {
        let found = need.look(
            |program| {
                assert_eq!(program, "unrealeditor.exe");
                open.clone()
            },
            || code.clone(),
        );
        (found.met, found.words)
    };
    let none = || Err("There's no git in D:\\Town.".to_string());
    assert_eq!(look(&unreal, Ok(true), none()), (false, "Unreal is still open. Close it first.".into()));
    assert_eq!(look(&unreal, Ok(false), none()), (true, "Unreal is closed.".into()));
    assert_eq!(look(&unreal, Err("Windows didn't say".into()), none()), (false, "Windows didn't say".into()));

    let branch = about(Kind::Branch, "feature/rain");
    for (code, met, words) in [
        (code("feature/rain", "1"), true, "The code is on feature/rain."),
        (code("main", "1"), false, "The code is on main, and this needs feature/rain."),
        (code("", "1"), false, "The code isn't on a branch now, and this needs feature/rain."),
        (none(), false, "There's no git in D:\\Town."),
    ] {
        assert_eq!(look(&branch, Ok(false), code), (met, words.into()));
    }

    let commit = about(Kind::Commit, "3f9c2b7e1d");
    for (code, met, words) in [
        (code("main", "3f9c2b7e1d4a5068"), true, "The code is at commit 3f9c2b7."),
        (code("main", "1a2b3c4d5e6f"), false, "The code is at commit 1a2b3c4, and this needs 3f9c2b7."),
        (code("main", ""), false, "The code has no commit yet, and this needs 3f9c2b7."),
    ] {
        assert_eq!(look(&commit, Ok(false), code), (met, words.into()));
    }
}
