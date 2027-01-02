use super::*;

const CASE: &str = "# Buy a loaf\nCase: Buy a loaf\nType: Quest\n**Part:** Shops\nAbout: Ana\nPage: bakery, [[ana]], bakery\n\n\
                    She sells one a day.\nCome early.\n\n- Go there [id: there]\n  There: `go bakery`\n- Buy it [page: till]\n  \
                    See: She wraps it [id: Buy]\n- Write it down\n  Run: echo [id: not this]\n\n```\nbag add\n```\n";

#[test]
fn it_says_what_its_about_and_has_steps_like_a_plans() {
    let case = read(CASE);
    assert_eq!((case.name.as_str(), case.title.as_str()), ("buy-a-loaf", "Buy a loaf"));
    let About { sort, part, who, pages } = &case.about;
    assert_eq!((sort.as_str(), part.as_str(), who.as_str()), ("Quest", "Shops", "Ana"));
    assert_eq!(pages, &["bakery", "ana"]);
    assert_eq!(case.text, "She sells one a day.\nCome early.");
    let keys: Vec<_> = case.steps.iter().map(|step| step.key.as_str()).collect();
    assert_eq!(keys, ["there", "buy", "write it down"]);
    assert_eq!(read("").steps.len(), 0);
}

#[test]
fn its_steps_say_whose_they_are_in_a_plan() {
    let case = read(CASE);
    let section = case.as_section(CASE, &case.about);
    assert_eq!(
        section,
        "## Buy a loaf\nCase: buy-a-loaf\n\nShe sells one a day.\nCome early.\n\n\
         - Go there [id: buy-a-loaf/there] [page: bakery]\n  There: `go bakery`\n\
         - Buy it [page: till] [id: buy-a-loaf/buy]\n  See: She wraps it\n\
         - Write it down [id: buy-a-loaf/write it down] [page: bakery]\n  Run: echo [id: not this]\n\n```\nbag add\n```\n"
    );
    let plan = plan::read(&format!("# One\n\n{section}"));
    let (theirs, own): (Vec<_>, Vec<_>) = (plan.steps().collect(), case.steps.iter().collect());
    assert_eq!(theirs.len(), own.len());
    for (its, own) in theirs.into_iter().zip(own) {
        assert_eq!((&its.key, &its.text), (&format!("buy-a-loaf/{}", own.key), &own.text));
        assert_eq!((&its.parts, &its.commands), (&own.parts, &own.commands));
    }
}

#[test]
fn a_label_is_changed_on_its_own_line() {
    let about = About { sort: "Look".into(), part: "Shops".into(), who: String::new(), pages: vec!["oven".into()] };
    let text = labelled(CASE, &about);
    assert_eq!(read(&text).about, about);
    assert!(text.starts_with("# Buy a loaf\nCase: Buy a loaf\nType: Look\nPart: Shops\nPage: oven\n\nShe"), "{text}");
    let keys = |text: &str| read(text).steps.into_iter().map(|step| step.key).collect::<Vec<_>>();
    assert_eq!(keys(&text), keys(CASE));
    let bare = "# A\n\n- Look\n";
    let about = About { sort: "Quest".into(), pages: vec!["a".into()], ..About::default() };
    assert_eq!(labelled(bare, &about), "# A\nType: Quest\nPage: a\n\n- Look\n");
    assert_eq!(with("# A\nPart: B\n\n- Look\n", Top::Case, "a"), "# A\nCase: a\nPart: B\n\n- Look\n");
}
