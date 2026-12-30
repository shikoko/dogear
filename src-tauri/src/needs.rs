//! Looks whether what a step's command needs is so now (notes/src/plan_before.rs): whether a program is closed, and which branch
//! or commit the project's code is on. It only looks, and never closes a program or changes git.

use std::cell::OnceCell;
use std::path::Path;

use tauri::State;

use crate::error::{Error, Result};
use crate::git;
use crate::plan::Step;
use crate::plan_before::{Found, Need, before};
use crate::state::Dogear;
use crate::target;

/// How each of these is now. `folder` is where the project's code is, or empty if you haven't said.
fn look<'a>(needs: impl Iterator<Item = &'a Need>, folder: &Path) -> Vec<Found> {
    // Each is only looked up if something needs it, and once.
    let (programs, code) = (OnceCell::new(), OnceCell::new());
    let is_open = |program: &str| {
        let all = programs.get_or_init(|| {
            target::programs().map_err(|problem| format!("Dogear couldn't see which programs are open: {problem}"))
        });
        all.as_ref().map(|all| all.contains(program)).map_err(String::clone)
    };
    let checked_out = || {
        let code = code.get_or_init(|| match folder.as_os_str().is_empty() {
            true => Err("Dogear doesn't know yet where the code is.".to_string()),
            false => git::checked_out(folder).map_err(|problem| problem.to_string()),
        });
        code.clone()
    };
    needs.map(|need| need.look(is_open, checked_out)).collect()
}

/// Whether this command of the step can run. The error says what isn't as it should be.
pub fn check(step: &Step, command: &str, folder: &Path) -> Result<()> {
    let found = look(before(step, command), folder).into_iter().filter(|found| !found.met);
    let words: Vec<_> = found.map(|found| found.words).collect();
    if words.is_empty() { Ok(()) } else { Err(Error::said(words.join(" "))) }
}

/// For the step that's showing, so that you know before you press Run.
#[tauri::command(async)]
pub fn look_at_needs(dogear: State<'_, Dogear>, project: String, needs: Vec<Need>) -> Vec<Found> {
    let folder = dogear.settings().folders.get(&project).cloned().unwrap_or_default();
    look(needs.iter(), Path::new(&folder))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::read;

    /// The program that these tests are.
    fn this() -> String {
        let path = std::env::current_exe().unwrap();
        path.file_name().unwrap().to_string_lossy().to_string()
    }

    #[test]
    fn a_command_waits_for_what_is_above_it() {
        let folder = tempfile::tempdir().unwrap();
        let git = folder.path().join(".git");
        std::fs::create_dir(&git).unwrap();
        std::fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        let text = format!(
            "- Build\n  Run: git pull\n  Needs: closed no-such-program.exe\n  Needs: branch main\n  Run: build.bat\n  \
             Needs: closed the tests ({})\n  Needs: branch feature/rain\n  Run: pack.bat",
            this().to_uppercase()
        );
        let plan = read(&text);
        let step = plan.steps().next().unwrap();
        let said = |command: &str| check(step, command, folder.path()).map_err(|problem| problem.to_string());
        assert_eq!((said("git pull"), said("build.bat")), (Ok(()), Ok(())));
        let why = "the tests is still open. Close it first. The code is on main, and this needs feature/rain.";
        assert_eq!(said("pack.bat"), Err(why.into()));
    }

    #[test]
    fn without_a_folder_only_the_programs_are_known() {
        let plan = read("- Build\n  Needs: closed no-such-program.exe\n  Needs: branch main\n  Run: build.bat");
        let step = plan.steps().next().unwrap();
        let found: Vec<_> = look(before(step, "build.bat"), Path::new("")).into_iter().map(|it| it.met).collect();
        assert_eq!(found, [true, false]);
    }
}
