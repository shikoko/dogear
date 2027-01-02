use chrono::TimeZone;

use super::*;

const PLAN: &str = "# Rain\nBranch: rain\nVersion: 0.4\n\n- Make it rain [id: wet]\n  Do: Rain: `weather rain`\n- Look up [id: up]\n- Stop the rain [id: dry]\n  Do: Stop it: `weather clear`\n";

fn at(second: u32) -> DateTime<Local> {
    Local.with_ymd_and_hms(2027, 1, 1, 14, 30, second).unwrap()
}

struct Town {
    store: Store,
    _folder: tempfile::TempDir,
}

impl Town {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        store.add_plan("Town", PLAN, Local::now()).unwrap();
        Self { store, _folder: folder }
    }

    fn plan(&self) -> ListedPlan {
        self.store.plan("Town", "rain").unwrap()
    }

    fn run(&self) -> TestRun {
        self.plan().run.unwrap()
    }

    fn begin(&self, now: DateTime<Local>) -> PathBuf {
        self.store.begin_test_run("Town", "rain", Starts { version: "0.4.1".into(), ..Starts::default() }, now).unwrap()
    }

    /// Does a step, with a film.
    fn film(&self, folder: &Path, step: &str) {
        let film = format!("{step}.mp4");
        fs::write(folder.join(&film), "film").unwrap();
        self.store.run_goes_to("Town", "rain", step).unwrap();
        let ran =
            RanStep { step: step.into(), film, moments: vec!["../../settings.json".into()], ..RanStep::default() };
        self.store.keep_ran("Town", "rain", ran).unwrap();
    }
}

#[test]
fn each_step_is_kept_as_it_is_done_and_answers_nothing() {
    let town = Town::new();
    assert_eq!(town.plan().run, None);
    let before = town.store.plans_stamp();
    let folder = town.begin(at(0));
    assert_ne!(town.store.plans_stamp(), before);
    assert_eq!(folder.file_name().unwrap(), "rain.run");
    town.film(&folder, "wet");
    let run = town.run();
    assert!(run.is_going());
    assert_eq!((run.version.as_str(), run.on.as_str(), run.folder), ("0.4.1", "wet", folder.clone()));
    town.film(&folder, "dry");
    town.store.end_test_run("Town", "rain", None, at(50)).unwrap();
    let plan = town.plan();
    let run = plan.run.as_ref().unwrap();
    assert!(!run.is_going());
    assert_eq!(run.steps.iter().map(|ran| ran.step.as_str()).collect::<Vec<_>>(), ["wet", "dry"]);
    assert!(run.at_step(plan.step("dry").unwrap()).is_some());
    assert!(run.at_step(plan.step("up").unwrap()).is_none());
    assert!(plan.answers.is_empty());
    assert!(!fs::read_to_string(folder.join(ABOUT)).unwrap().contains("folder"));
}

#[test]
fn a_name_that_leads_out_of_the_folder_is_left_out() {
    let town = Town::new();
    let folder = town.begin(Local::now());
    town.film(&folder, "wet");
    let run = town.run();
    assert_eq!(run.steps[0].moments, Vec::<String>::new());
    assert!(run.has("wet.mp4") && !run.has("../../settings.json"));
    assert_eq!(town.store.run_files_to_send(&town.plan()), ["wet.mp4"]);
}

#[test]
fn a_new_run_takes_the_place_of_the_last_one() {
    let town = Town::new();
    let folder = town.begin(at(0));
    town.film(&folder, "wet");
    town.begin(at(30));
    assert!(town.run().steps.is_empty());
    assert!(!folder.join("wet.mp4").exists());
    // It's from long ago, so nothing of it is sent any more.
    town.film(&folder, "wet");
    let mut plan = town.plan();
    plan.run.as_mut().unwrap().at = (Local::now() - TimeDelta::days(31)).to_rfc3339();
    assert_eq!(town.store.run_files_to_send(&plan), Vec::<String>::new());
}

#[test]
fn a_run_of_one_step_leaves_the_others_as_they_were() {
    let town = Town::new();
    let folder = town.begin(at(0));
    for step in ["wet", "dry"] {
        town.film(&folder, step);
    }
    town.store.end_test_run("Town", "rain", Some(Cut::Closed), at(20)).unwrap();
    let only = |step: &str, version: &str, second| {
        let starts = Starts { of: vec![step.into()], part: true, version: version.into() };
        town.store.begin_test_run("Town", "rain", starts, at(second)).unwrap();
    };
    only("dry", "0.4.2", 30);
    let run = town.run();
    assert!(run.is_going() && run.cut.is_none() && run.part);
    assert_eq!(
        run.steps.iter().map(|ran| (ran.step.as_str(), ran.version.as_str())).collect::<Vec<_>>(),
        [("wet", "0.4.1")]
    );
    assert!(folder.join("wet.mp4").exists() && !folder.join("dry.mp4").exists());
    town.film(&folder, "dry");
    town.store.end_test_run("Town", "rain", None, at(40)).unwrap();
    // One in the same version again, and the first one still says which version that was.
    only("dry", "0.4.2", 50);
    town.film(&folder, "dry");
    town.store.end_test_run("Town", "rain", None, at(55)).unwrap();
    let plan = town.plan();
    let run = plan.run.as_ref().unwrap();
    assert_eq!(run.steps.iter().map(|ran| ran.version.as_str()).collect::<Vec<_>>(), ["0.4.1", ""]);
    let words = crate::test_run_words::whole(&plan, run, &town.store.who("Town"));
    assert!(words.contains("The person only ran \"Stop the rain\"."), "{words}");
    assert!(words.contains("1. \"Make it rain\", from an earlier run in version 0.4.1"), "{words}");
    // A whole one takes the place of all of them.
    town.begin(at(58));
    assert!(town.run().steps.is_empty() && !folder.join("wet.mp4").exists());
}

#[test]
fn a_step_that_the_app_runs_nothing_of_is_left_to_you() {
    let town = Town::new();
    let starts = Starts { of: vec!["wet".into()], ..Starts::default() };
    town.store.begin_test_run("Town", "rain", starts, at(0)).unwrap();
    let ran = RanStep { step: "wet".into(), left: vec!["fps on".into()], ..RanStep::default() };
    town.store.keep_ran("Town", "rain", ran).unwrap();
    town.store.end_test_run("Town", "rain", None, at(9)).unwrap();
    let plan = town.plan();
    let words = crate::test_run_words::whole(&plan, plan.run.as_ref().unwrap(), &town.store.who("Town"));
    assert!(words.contains("It did 1 step.\n"), "{words}");
    assert!(words.contains("Left out `fps on`, as the app doesn't run that for Dogear"), "{words}");
    assert!(words.contains("the app doesn't run their commands for Dogear:\n- \"Stop the rain\"\n"), "{words}");
    assert!(words.contains("can't do them by itself:\n- \"Look up\"\n"), "{words}");
}

#[test]
fn a_step_in_other_words_keeps_its_film() {
    let town = Town::new();
    town.store.add_plan("Town", "# Snow\nBranch: snow\n\n- Make it snow\n  Do: Snow: `weather snow`\n", at(0)).unwrap();
    let key = |plan: &ListedPlan| plan.plan.steps().next().unwrap().key.clone();
    let plan = town.store.plan("Town", "snow").unwrap();
    let was = key(&plan);
    town.store.begin_test_run("Town", "snow", Starts { version: "".into(), ..Starts::default() }, at(1)).unwrap();
    town.store.keep_ran("Town", "snow", RanStep { step: was.clone(), ..RanStep::default() }).unwrap();
    let text = fs::read_to_string(&plan.file).unwrap().replace("- Make it snow", "- Make it snow [id: snow]");
    fs::write(&plan.file, text).unwrap();
    let plan = town.store.plan("Town", "snow").unwrap();
    assert_ne!(key(&plan), was);
    assert_eq!(plan.run.unwrap().steps[0].step, key(&town.store.plan("Town", "snow").unwrap()));
}

#[test]
fn one_that_dogear_was_closed_in_is_over_the_next_time() {
    let town = Town::new();
    town.begin(at(0));
    town.store.no_test_run_goes_on(at(40));
    let run = town.run();
    assert_eq!((run.is_going(), run.cut), (false, Some(Cut::Quit)));
    // One that ended by itself stays as it is.
    town.begin(at(41));
    town.store.end_test_run("Town", "rain", Some(Cut::Closed), at(42)).unwrap();
    town.store.no_test_run_goes_on(at(50));
    assert_eq!(town.run().cut, Some(Cut::Closed));
}

#[test]
fn the_log_is_kept_with_its_first_errors() {
    let folder = tempfile::tempdir().unwrap();
    let mut log = String::from("Rain on\n");
    for number in 0..8 {
        log += &format!("Error: no cloud {number}{}\n", "!".repeat(300));
    }
    let mut ran = RanStep::default();
    keep_printed(folder.path(), "a.txt", log.as_bytes(), &mut ran).unwrap();
    assert_eq!((ran.printed.as_str(), ran.lines, ran.wrong), ("a.txt", 9, 8));
    assert_eq!(ran.errors.iter().map(|line| line.number).collect::<Vec<_>>(), [2, 3, 4, 5, 6]);
    assert!(ran.errors[0].text.starts_with("Error: no cloud 0") && ran.errors[0].text.len() == LONGEST_ERROR);
    assert!(ran.is_odd());
    let mut quiet = RanStep::default();
    keep_printed(folder.path(), "b.txt", b"", &mut quiet).unwrap();
    assert_eq!(quiet, RanStep::default());
    assert!(!folder.path().join("b.txt").exists());
}

#[test]
fn of_two_runs_the_newer_one_stays() {
    let run = |at: &str, steps: usize, ended: &str| {
        serde_json::to_string(&TestRun {
            at: at.into(),
            ended: ended.into(),
            steps: vec![RanStep::default(); steps],
            ..TestRun::default()
        })
        .unwrap()
    };
    let (early, late) = (run("2027-01-01T14:00:00Z", 4, "x"), run("2027-01-01T15:00:00+00:00", 1, ""));
    assert_eq!(both(&early, &late).unwrap(), late);
    assert_eq!(both(&late, &early).unwrap(), late);
    let (going, over) = (run("2027-01-01T14:00:00Z", 4, ""), run("2027-01-01T14:00:00Z", 4, "x"));
    assert_eq!(both(&going, &over).unwrap(), over);
    assert_eq!(both(&over, &going).unwrap(), over);
}

#[test]
fn an_agent_reads_what_was_written_down_waited_for_and_repeated() {
    let town = Town::new();
    town.begin(at(0));
    let command = |command: &str| RanCommand { command: command.into(), ..RanCommand::default() };
    let commands = vec![
        RanCommand { written: true, said: "3".into(), ..command("bag count") },
        RanCommand { waited: Some(75), said: "yes".into(), ..command("door is open") },
        RanCommand { waited: Some(20), refused: "It said no.".into(), ..command("shop is open") },
        RanCommand { times: Some(5), ..command("bell ring") },
        RanCommand { times: Some(2), refused: "The rope broke.".into(), ..command("rope pull") },
        RanCommand { times: Some(0), refused: "There's no horn.".into(), ..command("horn blow") },
    ];
    let speed = Some(Speed { usual: 58.0, lowest: 31.0 });
    let ran = RanStep { step: "wet".into(), commands, speed, ..RanStep::default() };
    town.store.keep_ran("Town", "rain", ran).unwrap();
    let plan = town.plan();
    let words = crate::test_run_words::whole(&plan, plan.run.as_ref().unwrap(), &town.store.who("Town"));
    for said in [
        "Wrote down `bag count`: it said 3.",
        "Waited until `door is open` says yes: that took 1 min 15 s.",
        "Waited until `shop is open` says yes, for 20 s, and that didn't work: It said no.",
        "Gave it `bell ring` 5 times.",
        "Gave it `rope pull` 2 times, and then it didn't work any more: The rope broke.",
        "Gave it `horn blow`, and that didn't work: There's no horn.",
        "It ran at 58 frames a second on average, and 31 in the slowest second",
    ] {
        assert!(words.contains(said), "{said}\n\n{words}");
    }
}
