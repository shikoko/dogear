use super::*;
use crate::plan_result_notes::ON_THE_WAY;
use crate::plan_said::Wrong;

const PLAN: &str = "# Rain\nBranch: rain\n- The lamps come on [id: lamps]\n- Walk home [id: walk]\n";

struct Test {
    store: Store,
    name: String,
    _folder: tempfile::TempDir,
}

impl Test {
    fn new(plan: &str) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_path_buf());
        let name = store.add_plan("Town", plan, Local::now()).unwrap().name;
        Self { store, name, _folder: folder }
    }

    fn plan(&self) -> ListedPlan {
        self.store.plan("Town", &self.name).unwrap()
    }

    fn note(&self, key: &str, text: &str) -> String {
        let note = Note { text: text.into(), ..Note::default() };
        self.store.note_at("Town", &self.name, key, &note, Local::now()).unwrap().id
    }

    fn say(&self, key: &str, answer: Option<(Verdict, &str)>) {
        self.store.answer_step("Town", &self.name, key, answer, true).unwrap();
    }

    fn wrong(&self, key: &str) {
        self.store.wrong_as_noted("Town", &self.name, key).unwrap();
    }

    fn type_wrong(&self, key: &str, text: &str) -> Wrong {
        let note = Note { text: text.into(), ..Note::default() };
        self.store.wrong_at("Town", &self.name, key, &note, Local::now()).unwrap()
    }

    /// The agent says that it's fixed.
    fn fix(&self, id: &str) {
        self.store.change("Town", id, |it| (it.status, it.fix) = (Status::Check, "Did it".into())).unwrap();
    }

    fn status(&self, id: &str) -> Status {
        self.store.one("Town", id).unwrap().note.status
    }

    fn results(&self) -> String {
        self.store.results("Town", Some(&self.name)).unwrap().text
    }

    fn page(&self, id: &str) -> String {
        self.store.root().join("Town").join(id).join("note.md").display().to_string()
    }
}

#[test]
fn a_step_is_wrong_with_the_notes_you_made_there() {
    let test = Test::new(PLAN);
    assert!(test.store.wrong_as_noted("Town", &test.name, "lamps").is_err());
    let (one, two) = (test.note("lamps", "One is dark"), test.note("lamps", "Two blink"));
    let plan = test.plan();
    assert!(plan.answers.is_empty() && plan.on == "lamps");
    assert_eq!(plan.noted["lamps"], [one.clone(), two.clone()]);
    test.wrong("lamps");
    let plan = test.plan();
    let said = &plan.answers["lamps"];
    assert_eq!(
        (said.verdict, said.text.as_str(), plan.on.as_str()),
        (Verdict::Wrong, "One is dark\nTwo blink", "walk")
    );
    assert_eq!((&said.note, &said.notes), (&one, &vec![one.clone(), two.clone()]));
    let words = format!(
        "- Wrong: The lamps come on\n  \"One is dark\"\n  {}\n  \"Two blink\"\n  {}\n",
        test.page(&one),
        test.page(&two)
    );
    assert!(test.results().contains(&words), "{}", test.results());
    assert!(!test.results().contains(ON_THE_WAY));
}

#[test]
fn what_you_type_at_wrong_comes_after_what_you_noted() {
    let test = Test::new(PLAN);
    test.note("lamps", "One is dark");
    assert!(matches!(test.type_wrong("lamps", "Two blink"), Wrong::New(_)));
    assert_eq!(test.plan().answers["lamps"].text, "One is dark\nTwo blink");
    // More that's wrong with a step that's wrong already.
    let third = test.note("lamps", "The third hums");
    let said = test.plan().answers["lamps"].clone();
    assert_eq!((said.text.as_str(), said.notes.len()), ("One is dark\nTwo blink\nThe third hums", 3));
    // Other words for one of them.
    test.store.edit("Town", &third, "The third sings").unwrap();
    assert_eq!(test.plan().answers["lamps"].text, "One is dark\nTwo blink\nThe third sings");
}

#[test]
fn only_one_note_is_kept_as_before() {
    let test = Test::new(PLAN);
    let Wrong::New(made) = test.type_wrong("lamps", "One is dark") else { panic!() };
    let said = test.plan().answers["lamps"].clone();
    assert_eq!((said.note.as_str(), said.notes.is_empty()), (made.id.as_str(), true));
}

#[test]
fn a_step_that_went_well_has_its_notes_apart_from_it() {
    let test = Test::new(PLAN);
    let dog = test.note("lamps", "The dog is gone");
    test.say("lamps", Some((Verdict::Done, "")));
    let plan = test.plan();
    assert_eq!((&plan.noted["lamps"], plan.step("lamps").unwrap().note.as_str()), (&vec![dog.clone()], ""));
    assert!(test.results().contains(&format!("{ON_THE_WAY}\n- \"The dog is gone\", made at \"The lamps come on\"\n")));
    // The fix of it says nothing about the step.
    test.fix(&dog);
    assert_eq!(test.plan().answers["lamps"].verdict, Verdict::Done);
}

#[test]
fn a_note_about_something_else_says_so() {
    let test = Test::new(PLAN);
    let note = Note { text: "The shop is closed".into(), plan: test.name.clone(), ..Note::default() };
    test.store.create("Town", &note, Local::now()).unwrap();
    assert!(test.plan().noted.is_empty());
    assert!(test.results().contains(&format!("{ON_THE_WAY}\n- \"The shop is closed\", not about a step\n")));
}

#[test]
fn you_look_at_the_fixes_one_after_the_other() {
    let test = Test::new(PLAN);
    let (one, two) = (test.note("lamps", "One is dark"), test.note("lamps", "Two blink"));
    test.wrong("lamps");
    let checks = || test.plan().step("lamps").unwrap().note.clone();
    test.fix(&one);
    assert!(checks() == two && test.plan().answers.contains_key("lamps"), "it's wrong while one of them is");
    test.fix(&two);
    assert!(checks() == one && !test.plan().answers.contains_key("lamps"));
    test.say("lamps", Some((Verdict::Done, "")));
    assert_eq!((test.status(&one), test.status(&two)), (Status::Fixed, Status::Check));
    assert!(checks() == two && test.plan().on == "lamps" && !test.plan().answers.contains_key("lamps"));
    test.say("lamps", Some((Verdict::Done, "")));
    assert_eq!((test.status(&two), test.plan().on.as_str()), (Status::Fixed, "walk"));
    assert_eq!(test.plan().answers["lamps"].verdict, Verdict::Done);
}

#[test]
fn a_fix_that_didnt_do_it_goes_back_and_the_other_one_waits() {
    let test = Test::new(PLAN);
    let (one, two) = (test.note("lamps", "One is dark"), test.note("lamps", "Two blink"));
    test.wrong("lamps");
    test.fix(&one);
    test.fix(&two);
    assert!(matches!(test.type_wrong("lamps", "Still dark"), Wrong::SentBack(id) if id == one));
    let said = test.plan().answers["lamps"].clone();
    assert_eq!(
        (said.text.as_str(), &said.notes, said.before.len()),
        ("Still dark", &vec![one.clone(), two.clone()], 1)
    );
    let words = format!("- Wrong: The lamps come on\n  \"Still dark\"\n  {}\n", test.page(&one));
    assert!(test.results().contains(&words) && !test.results().contains("Two blink"), "{}", test.results());
    test.fix(&one);
    let plan = test.plan();
    assert!(plan.step("lamps").unwrap().note == one && !plan.answers.contains_key("lamps"));
}

#[test]
fn a_fix_can_be_wrong_with_what_you_noted_since() {
    let test = Test::new(PLAN);
    let Wrong::New(first) = test.type_wrong("lamps", "One is dark") else { panic!() };
    test.fix(&first.id);
    let new = test.note("lamps", "All are dark");
    assert_eq!(test.plan().noted["lamps"], std::slice::from_ref(&new));
    test.wrong("lamps");
    assert_eq!(test.status(&first.id), Status::Claude);
    let words = format!("  \"All are dark\"\n  {}\n  {}\n", test.page(&first.id), test.page(&new));
    assert!(test.results().contains(&words), "{}", test.results());
}

#[test]
fn undo_leaves_the_notes_at_the_step() {
    let test = Test::new(PLAN);
    let one = test.note("lamps", "One is dark");
    test.wrong("lamps");
    test.say("lamps", None);
    let plan = test.plan();
    assert!(plan.answers.is_empty() && plan.noted["lamps"] == [one.clone()]);
    test.wrong("lamps");
    assert_eq!(test.plan().answers["lamps"].note, one);
}

#[test]
fn the_notes_go_along_with_a_step_that_changes() {
    let test = Test::new("# Rain\nBranch: rain\n- The lamps come on\n- Walk home\n");
    let one = test.note("the lamps come on", "One is dark");
    let send = |lamps: &str| {
        let text = format!("# Rain\nBranch: rain\n- {lamps}\n- Walk home\n");
        test.store.add_plan("Town", &text, Local::now()).unwrap();
        test.plan().noted
    };
    assert_eq!(send("The lamps come on [id: lamps]"), Noted::from([("lamps".into(), vec![one.clone()])]));
    let noted = send("The lamps come on [id: lamps] [note: 1 a] [note: 2 b]");
    assert_eq!(noted, Noted::from([("lamps [1 a]".into(), vec![one.clone()])]));
    send("All lamps come on [id: lamps]");
    test.wrong("lamps");
    assert_eq!(test.plan().answers["lamps"].text, "One is dark");
}
