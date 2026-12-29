use super::*;

use crate::plan_testers::Testers;

const BOGDAN: u32 = 1;
const ANA: u32 = 2;
const TOM: u32 = 3;

const PLAN: &str = "# How walking looks\nBranch: walk\nFor: everyone\n## The walk\n- The walk looks natural\n- The arms swing\n\
                    ## Questions\n- What would you change?\n";

struct Town {
    store: Store,
    _folder: tempfile::TempDir,
}

impl Town {
    fn new(plan: &str) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let town = Self { store: Store::new(folder.path().to_path_buf()), _folder: folder };
        town.is_for(BOGDAN);
        town.store.add_plan("Town", plan, Local::now()).unwrap();
        town
    }

    /// The same files, as this person's PC has them.
    fn is_for(&self, me: u32) -> &Self {
        self.with(me, &[BOGDAN, ANA, TOM])
    }

    fn with(&self, me: u32, members: &[u32]) -> &Self {
        let names = [(BOGDAN, "Bogdan".to_string()), (ANA, "Ana".into()), (TOM, "Tom".into())];
        let names = names.into_iter().filter(|(number, _)| members.contains(number) || *number == TOM).collect();
        self.store.keep_who("Town", Who { me, names, members: members.into(), ..Who::default() }).unwrap();
        self
    }

    fn plan(&self) -> ListedPlan {
        self.store.plan("Town", "walk").unwrap()
    }

    fn says(&self, me: u32, key: &str, verdict: Verdict, text: &str) {
        self.is_for(me).store.answer_step("Town", "walk", key, Some((verdict, text)), true).unwrap();
    }

    fn apart(&self) -> Vec<String> {
        self.plan().each.unwrap().apart
    }

    fn results(&self) -> String {
        self.store.results("Town", Some("walk")).unwrap().text
    }
}

const WALK: &str = "the walk looks natural";
const ARMS: &str = "the arms swing";
const CHANGE: &str = "what would you change?";

#[test]
fn each_of_you_answers_all_of_it() {
    let town = Town::new(PLAN);
    assert_eq!((town.plan().testers, town.plan().left()), (Testers::Everyone, 3));
    town.says(BOGDAN, WALK, Verdict::Done, "");
    town.says(BOGDAN, ARMS, Verdict::Done, "");
    town.says(ANA, WALK, Verdict::Wrong, "The feet slide");
    let plan = town.plan();
    assert_eq!((plan.left(), plan.on.as_str(), plan.answers.len()), (2, ARMS, 1));
    let far = |plan: &ListedPlan| plan.others().iter().map(|it| (it.who.name.clone(), it.left)).collect::<Vec<_>>();
    assert_eq!(far(&plan), [("Bogdan".into(), 1), ("Tom".into(), 3)]);
    let plan = town.is_for(BOGDAN).plan();
    assert_eq!((plan.left(), plan.on.as_str(), plan.answers[WALK].verdict), (1, CHANGE, Verdict::Done));
    assert_eq!(far(&plan), [("Ana".into(), 2), ("Tom".into(), 3)]);
    // Taking yours back leaves hers.
    town.store.answer_step("Town", "walk", WALK, None, false).unwrap();
    assert_eq!(town.plan().left(), 2);
    assert_eq!(town.is_for(ANA).plan().answers[WALK].text, "The feet slide");
}

#[test]
fn its_finished_once_everyone_is_and_you_chose_where_you_dont_agree() {
    let town = Town::new(PLAN);
    for person in [BOGDAN, ANA, TOM] {
        let verdict = if person == BOGDAN { Verdict::Done } else { Verdict::Wrong };
        town.says(person, WALK, verdict, if person == BOGDAN { "" } else { "The feet slide" });
        town.says(person, ARMS, Verdict::Done, "");
        assert!(!town.plan().waits_for_others());
        town.says(person, CHANGE, Verdict::Done, &format!("Nothing, says {person}"));
        assert_eq!(town.plan().waits_for_others(), person != TOM);
    }
    assert!(!town.plan().is_finished() && town.plan().is_live());
    assert_eq!(town.apart(), [WALK], "what you'd change isn't something to agree on");
    assert!(town.store.choose_answer("Town", "walk", CHANGE, 4).is_err());
    town.store.choose_answer("Town", "walk", WALK, ANA).unwrap();
    let plan = town.plan();
    assert!(plan.is_finished() && plan.is_done() && plan.is_live(), "the agent doesn't know yet");
    assert_eq!(plan.each.unwrap().chosen[WALK].person, ANA);
    town.store.told_results("Town", "walk", &[]).unwrap();
    assert!(!town.plan().is_live() && !town.is_for(ANA).plan().is_live());

    // Somebody has something new to say, so what you chose is old.
    std::thread::sleep(std::time::Duration::from_millis(2));
    town.says(ANA, WALK, Verdict::Wrong, "Now the hands");
    assert!(!town.plan().is_finished());
    town.says(ANA, WALK, Verdict::Done, "");
    town.says(TOM, WALK, Verdict::Done, "");
    assert!(town.apart().is_empty() && town.plan().is_finished());
}

#[test]
fn only_who_was_there_is_waited_for() {
    let town = Town::new(PLAN);
    let steps = [WALK, ARMS, CHANGE];
    let answer = |me: u32, members: &[u32]| {
        for key in steps {
            town.with(me, members).store.answer_step("Town", "walk", key, Some((Verdict::Done, "Fine")), true).unwrap();
        }
    };
    answer(BOGDAN, &[BOGDAN, ANA]);
    assert!(!town.plan().is_finished());
    // Ana left, and Tom came after it began.
    assert!(town.with(BOGDAN, &[BOGDAN, TOM]).plan().is_finished());
    let plan = town.with(TOM, &[BOGDAN, TOM]).plan();
    assert!(plan.is_finished() && plan.left() == 3, "Tom can still answer it");
    answer(TOM, &[BOGDAN, TOM]);
    assert!(town.results().contains("Bogdan and me"), "{}", town.results());
}

#[test]
fn the_agent_reads_what_everyone_says() {
    let town = Town::new(PLAN);
    town.says(BOGDAN, WALK, Verdict::Done, "");
    town.says(ANA, WALK, Verdict::Wrong, "The feet slide");
    for person in [BOGDAN, ANA, TOM] {
        town.says(person, ARMS, Verdict::Done, "");
    }
    town.says(ANA, CHANGE, Verdict::Done, "The hat");
    town.is_for(BOGDAN);
    let results = town.results();
    for words in [
        "went so far, from Dogear",
        "Everyone tests this plan, and each of us answers every step: Ana, Tom and me.\nTom has 2 steps of 3 left.\nI have 1 step \
         of 3 left.\n",
        "\nThe walk:\n- The walk looks natural\n  Me: done\n  Ana: wrong. \"The feet slide\"\n  Tom: not yet\n  We don't agree, and \
         haven't chosen whose answer counts.\n- Done, say all of us: The arms swing\n",
        "- What would you change?\n  Me: not yet\n  Ana: The hat\n  Tom: not yet\n",
    ] {
        assert!(results.contains(words), "{words}\n\n{results}");
    }
    town.store.choose_answer("Town", "walk", WALK, BOGDAN).unwrap();
    assert!(town.results().contains("We don't agree, and my answer counts."));
    town.store.choose_answer("Town", "walk", WALK, ANA).unwrap();
    assert!(town.results().contains("We don't agree, and Ana's answer counts."));
}

#[test]
fn answers_from_before_it_was_for_everyone_stay_with_whoever_gave_them() {
    let town = Town::new(&PLAN.replace("For: everyone\n", ""));
    town.says(BOGDAN, WALK, Verdict::Done, "");
    town.says(ANA, ARMS, Verdict::Wrong, "They're stiff");
    assert_eq!(town.plan().testers, Testers::Anyone);
    town.store.add_plan("Town", PLAN, Local::now()).unwrap();
    let plan = town.plan();
    assert_eq!((plan.answers.len(), plan.answers[ARMS].text.as_str()), (1, "They're stiff"));
    let plan = town.is_for(BOGDAN).plan();
    assert_eq!((plan.answers.len(), plan.answers[WALK].verdict), (1, Verdict::Done));
}

#[test]
fn a_step_in_other_words_keeps_everyones_answers() {
    let town = Town::new(&PLAN.replace("natural", "natural [id: walk]"));
    town.says(BOGDAN, "walk", Verdict::Done, "");
    town.says(ANA, "walk", Verdict::Wrong, "The feet slide");
    town.store
        .add_plan("Town", &PLAN.replace("natural", "natural in the snow [id: snow] [was: walk]"), Local::now())
        .unwrap();
    let before = town.plan().answers.len() + town.is_for(BOGDAN).plan().answers.len();
    town.store.add_plan("Town", &PLAN.replace("natural", "right"), Local::now()).unwrap();
    // What was said about a step that's gone is kept for the agent.
    let earlier = town.store.earlier("Town", "walk");
    assert!(before <= 2 && earlier.iter().any(|it| it.text.contains("says Bogdan")), "{earlier:?}");
}

#[test]
fn a_note_is_wrong_if_its_wrong_for_anybody() {
    let town = Town::new(PLAN);
    let store = &town.store;
    let id = store.create("Town", &Note { text: "The bench".into(), ..Note::default() }, Local::now()).unwrap().id;
    let fix = || store.change("Town", &id, |note| (note.status, note.fix) = (Status::Check, "Moved".into())).unwrap();
    let status = || store.note_of("Town", &id).unwrap().status;
    fix();
    let plan = format!("{PLAN}- The bench is gone [note: {id}] [id: bench]\n");
    store.add_plan("Town", &plan, Local::now()).unwrap();
    let key = town.plan().plan.steps().find(|step| step.note == id).unwrap().key.clone();

    town.says(BOGDAN, &key, Verdict::Done, "");
    assert_eq!(status(), Status::Fixed);
    assert!(!town.is_for(ANA).plan().answers.contains_key(&key), "Bogdan's answer isn't hers");
    town.says(ANA, &key, Verdict::Wrong, "Still there");
    assert_eq!(status(), Status::Claude);
    assert_eq!(town.apart(), std::slice::from_ref(&key));
    town.says(TOM, &key, Verdict::Done, "");
    assert_eq!(status(), Status::Claude, "it's still wrong for Ana");
    town.says(TOM, &key, Verdict::Wrong, "I see it too");
    let note = store.note_of("Town", &id).unwrap();
    assert_eq!((note.still_wrong[0].text.as_str(), note.added[0].text.as_str()), ("Still there", "I see it too"));

    // Everyone looks at the next fix.
    fix();
    for person in [BOGDAN, ANA, TOM] {
        assert!(!town.is_for(person).plan().answers.contains_key(&key), "{person}");
    }
    town.says(BOGDAN, &key, Verdict::Done, "");
    town.says(ANA, &key, Verdict::Wrong, "Now it's too low");
    assert_eq!(status(), Status::Claude);
    store.choose_answer("Town", "walk", &key, BOGDAN).unwrap();
    assert_eq!(status(), Status::Fixed);
    assert_eq!(town.plan().answers[&key].text, "Now it's too low", "she still said it");
}
