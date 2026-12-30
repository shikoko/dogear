use super::*;

/// A project with a remote, both in a folder of their own.
struct Town {
    folder: tempfile::TempDir,
}

impl Town {
    fn new() -> Self {
        let town = Self { folder: tempfile::tempdir().unwrap() };
        town.git(".", &["init", "--quiet", "--bare", "--initial-branch=main", "remote"]);
        town.git(".", &["init", "--quiet", "--initial-branch=main", "Lantern Town"]);
        town.write("lamps.txt", "off\n");
        town.write("well.txt", "deep\n");
        town.commit("The town");
        town.git("Lantern Town", &["remote", "add", "origin", "../remote"]);
        town.git("Lantern Town", &["push", "--quiet", "--set-upstream", "origin", "main"]);
        town
    }

    fn here(&self) -> PathBuf {
        self.folder.path().join("Lantern Town")
    }

    fn git(&self, place: &str, with: &[&str]) -> String {
        let who = ["-c", "user.name=A", "-c", "user.email=a@example.com", "-c", "commit.gpgsign=false"];
        let mut git = Command::new("git");
        git.args(who).args(["-c", "core.autocrlf=false"]).args(with).current_dir(self.folder.path().join(place));
        for name in ELSEWHERE {
            git.env_remove(name);
        }
        let done = git.output().unwrap();
        assert!(done.status.success(), "{with:?}: {}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8_lossy(&done.stdout).trim().to_string()
    }

    fn write(&self, name: &str, text: &str) {
        let file = self.here().join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    fn commit(&self, message: &str) {
        self.git("Lantern Town", &["add", "--all"]);
        self.git("Lantern Town", &["commit", "--quiet", "--message", message]);
    }

    /// Someone else pushes a commit.
    fn change_elsewhere(&self) {
        self.git(".", &["clone", "--quiet", "remote", "elsewhere"]);
        fs::write(self.folder.path().join("elsewhere/well.txt"), "dry\n").unwrap();
        self.git("elsewhere", &["commit", "--quiet", "--all", "--message", "The well"]);
        self.git("elsewhere", &["push", "--quiet"]);
    }

    /// Every file and folder here, git's own too, with its size and time.
    fn everything(&self) -> Vec<(PathBuf, u64, std::time::SystemTime)> {
        let (mut all, mut left) = (Vec::new(), vec![self.here()]);
        while let Some(path) = left.pop() {
            let about = fs::metadata(&path).unwrap();
            if about.is_dir() {
                left.extend(fs::read_dir(&path).unwrap().map(|entry| entry.unwrap().path()));
            }
            all.push((path, if about.is_dir() { 0 } else { about.len() }, about.modified().unwrap()));
        }
        all.sort();
        all
    }
}

#[test]
fn it_says_the_branch_the_commit_and_whats_not_committed() {
    let town = Town::new();
    let clean = read(&town.here()).unwrap();
    assert_eq!((clean.branch.as_str(), clean.upstream.as_str()), ("main", "origin/main"));
    assert_eq!(clean.commit, town.git("Lantern Town", &["rev-parse", "HEAD"]));
    assert_eq!((clean.ahead, clean.behind, clean.uncommitted, clean.fetched), (Some(0), Some(0), 0, None));

    town.write("lamps.txt", "on\n");
    town.write("New street/bench number 1.txt", "a secret\n");
    town.write("Ștefan.txt", "");
    town.git("Lantern Town", &["add", "Ștefan.txt"]);
    fs::remove_file(town.here().join("well.txt")).unwrap();
    let git = read(&town.here()).unwrap();
    assert_eq!(git.uncommitted, 4);
    let mut files = git.files.clone();
    files.sort();
    let names =
        ["New street/bench number 1.txt (new)", "lamps.txt (changed)", "well.txt (deleted)", "Ștefan.txt (new)"];
    assert_eq!(files, names);
    // From a folder inside it, it's the same project.
    assert_eq!(read(&town.here().join("New street")).unwrap(), git);
}

#[test]
fn the_remote_is_as_it_was_at_the_last_fetch() {
    let town = Town::new();
    town.change_elsewhere();
    town.write("lamps.txt", "on\n");
    town.commit("The lamps");
    let before = read(&town.here()).unwrap();
    assert_eq!((before.ahead, before.behind), (Some(1), Some(0)));
    let stamp = Places::of(&town.here()).unwrap().stamp("origin/main");
    assert!(stamp == Places::of(&town.here()).unwrap().stamp("origin/main"));
    town.git("Lantern Town", &["fetch", "--quiet"]);
    let after = read(&town.here()).unwrap();
    assert_eq!((after.ahead, after.behind), (Some(1), Some(1)));
    assert!((Local::now().fixed_offset() - after.fetched.unwrap()).num_minutes() < 2);
    assert!(stamp != Places::of(&town.here()).unwrap().stamp("origin/main"));
}

#[test]
fn reading_changes_nothing_at_all() {
    let town = Town::new();
    town.change_elsewhere();
    // As large as before, so git has to look in it. And one that only has another time, which git would write down.
    town.write("lamps.txt", "0ff\n");
    let later = std::time::SystemTime::now() + Duration::from_secs(5);
    fs::File::options().write(true).open(town.here().join("well.txt")).unwrap().set_modified(later).unwrap();
    town.write("new.txt", "");
    let before = town.everything();
    let git = read(&town.here()).unwrap();
    assert_eq!((git.uncommitted, git.behind), (2, Some(0)));
    assert_eq!(town.everything(), before);
    // It would have, asked in the usual way.
    town.git("Lantern Town", &["status"]);
    assert_ne!(town.everything(), before);
}

#[test]
fn git_lfs_puts_nothing_in_the_project_either() {
    if !Command::new("git").args(["lfs", "version"]).output().is_ok_and(|lfs| lfs.status.success()) {
        eprintln!("Nothing is tested, as there's no Git LFS here.");
        return;
    }
    let town = Town::new();
    town.git("Lantern Town", &["lfs", "install", "--local"]);
    town.write(".gitattributes", "*.uasset filter=lfs diff=lfs merge=lfs -text\n");
    town.write("lamp.uasset", "one lamp");
    town.commit("A lamp");
    town.write("lamp.uasset", "two lamp");
    let before = town.everything();
    assert_eq!(read(&town.here()).unwrap().files, ["lamp.uasset (changed)"]);
    assert_eq!(town.everything(), before);
}

#[test]
fn a_program_that_the_project_names_isnt_started() {
    let town = Town::new();
    let started = town.folder.path().join("started");
    let program = format!("touch '{}'; false", started.display().to_string().replace('\\', "/"));
    town.git("Lantern Town", &["config", "core.fsmonitor", &program]);
    read(&town.here()).unwrap();
    assert!(!started.exists());
}

#[test]
fn many_files_are_counted_and_only_the_first_are_named() {
    let town = Town::new();
    for number in 0..60 {
        town.write(&format!("Saved/{number}.log"), "");
    }
    let git = read(&town.here()).unwrap();
    assert_eq!((git.uncommitted, git.files.len()), (60, NAMES));
}

#[test]
fn it_works_without_a_branch_a_remote_or_a_commit() {
    let town = Town::new();
    town.git("Lantern Town", &["checkout", "--quiet", "--detach"]);
    let loose = read(&town.here()).unwrap();
    assert_eq!((loose.branch.as_str(), loose.upstream.as_str(), loose.commit.len()), ("", "", 40));
    town.git("Lantern Town", &["checkout", "--quiet", "-b", "feature/rain"]);
    let new = read(&town.here()).unwrap();
    assert_eq!((new.branch.as_str(), new.upstream.as_str(), new.ahead), ("feature/rain", "", None));
    // The branch it follows was deleted.
    town.git("Lantern Town", &["push", "--quiet", "--set-upstream", "origin", "feature/rain"]);
    town.git("Lantern Town", &["push", "--quiet", "origin", "--delete", "feature/rain"]);
    let gone = read(&town.here()).unwrap();
    assert_eq!((gone.upstream.as_str(), gone.ahead, gone.behind), ("origin/feature/rain", None, None));

    town.git(".", &["init", "--quiet", "--initial-branch=main", "empty"]);
    let empty = read(&town.folder.path().join("empty")).unwrap();
    assert_eq!((empty.branch.as_str(), empty.commit.as_str()), ("main", ""));
}

#[test]
fn a_worktree_has_its_own_branch_and_the_projects_fetches() {
    let town = Town::new();
    town.git("Lantern Town", &["worktree", "add", "--quiet", "-b", "rain", "../rain"]);
    town.change_elsewhere();
    town.git("Lantern Town", &["fetch", "--quiet"]);
    let git = read(&town.folder.path().join("rain")).unwrap();
    assert!(git.branch == "rain" && git.fetched.is_some(), "{git:?}");
}

#[test]
fn files_in_conflict_say_so() {
    let town = Town::new();
    town.change_elsewhere();
    town.write("well.txt", "full\n");
    town.commit("Another well");
    town.git("Lantern Town", &["fetch", "--quiet"]);
    let who = ["-c", "user.name=A", "-c", "user.email=a@example.com"];
    let merge = Command::new("git").args(who).args(["merge", "origin/main"]).current_dir(town.here()).output().unwrap();
    assert!(!merge.status.success());
    assert_eq!(read(&town.here()).unwrap().files, ["well.txt (in conflict)"]);
}

#[test]
fn whats_wrong_is_said() {
    let folder = tempfile::tempdir().unwrap();
    let said = |folder: &Path| read(folder).unwrap_err().to_string();
    assert!(said(folder.path()).starts_with("There's no git in "));
    assert!(said(&folder.path().join("gone")).starts_with("There's no git in "));
    // An app has to say the full path. Otherwise it'd be a folder beside Dogear.
    assert_eq!(said(Path::new("notes")), "There's no git in notes.");
    fs::create_dir(folder.path().join(".git")).unwrap();
    assert!(said(folder.path()).starts_with("Git couldn't be read in "), "{}", said(folder.path()));
}

#[test]
fn a_git_that_never_ends_is_stopped() {
    let mut waits = Command::new("git");
    waits.args(["hash-object", "--stdin"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    // It waits for the end of what it's given, which this holds on to.
    let begun = Instant::now();
    let ended = run(waits, Duration::from_millis(200));
    assert!(ended.is_err_and(|problem| problem.to_string().contains("took longer")));
    assert!(begun.elapsed() < Duration::from_secs(30));
}

#[test]
fn what_is_checked_out_is_known_without_asking_git() {
    let town = Town::new();
    let git = |with: &[&str]| town.git("Lantern Town", with);
    let now = || checked_out(&town.here().join("src")).unwrap();
    let is = |branch: &str| CheckedOut { branch: branch.into(), commit: git(&["rev-parse", "HEAD"]) };
    assert_eq!(now(), is("main"));
    git(&["checkout", "--quiet", "-b", "feature/rain"]);
    town.write("lamps.txt", "on\n");
    town.commit("Rain");
    assert_eq!(now(), is("feature/rain"));
    // One whose name ends the same is another one.
    git(&["branch", "other/feature/rain", "main"]);
    git(&["pack-refs", "--all"]);
    assert!(!town.here().join(".git/refs/heads/feature/rain").exists());
    let before = town.everything();
    assert_eq!(now(), is("feature/rain"));
    assert_eq!(town.everything(), before);
    git(&["checkout", "--quiet", "--detach", "main"]);
    assert_eq!(now(), is(""));

    git(&["worktree", "add", "--quiet", "../beside", "other/feature/rain"]);
    let beside = checked_out(&town.folder.path().join("beside")).unwrap();
    assert_eq!((beside.branch.as_str(), beside.commit), ("other/feature/rain", git(&["rev-parse", "main"])));

    git(&["checkout", "--quiet", "--orphan", "empty"]);
    assert_eq!(now(), CheckedOut { branch: "empty".into(), commit: String::new() });
    let nowhere = tempfile::tempdir().unwrap();
    assert!(checked_out(nowhere.path()).unwrap_err().to_string().starts_with("There's no git in "));
}
