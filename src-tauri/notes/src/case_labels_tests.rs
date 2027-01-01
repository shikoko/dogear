use super::*;
use crate::case_sets::tests::store;

fn labels(sort: Option<&str>, part: Option<&str>) -> CaseLabels {
    CaseLabels { sort: sort.map(Into::into), part: part.map(Into::into), ..CaseLabels::default() }
}

#[test]
fn what_you_chose_stays() {
    let (_folder, store) = store();
    let about = || store.case("Town", "buy-a-loaf").unwrap().about;
    assert!(store.label_case_for_you("Town", "buy-a-loaf", &labels(Some("Errand"), Some("Food"))).unwrap().is_empty());
    assert_eq!((about().sort.as_str(), about().part.as_str()), ("Errand", "Food"));
    // The word there is for it already.
    store.label_case("Town", "buy-a-loaf", &labels(None, Some("lamp"))).unwrap();
    let kept = store.label_case_for_you("Town", "buy-a-loaf", &labels(Some("Quest"), Some("Food"))).unwrap();
    assert_eq!((kept, about().sort.as_str(), about().part.as_str()), (vec!["part"], "Quest", "Lamps"));
    let case = store.case("Town", "buy-a-loaf").unwrap();
    assert_eq!((case.yours, case.about.who.as_str()), (vec!["part"], "Ana"));
    assert!(store.case_text("Town", "buy-a-loaf").unwrap().contains("Part: Lamps\n"));
    assert!(store.label_case("Town", "buy-a-loaf", &labels(Some(""), None)).is_err());
}

#[test]
fn a_part_is_the_same_word_in_notes_and_test_cases() {
    let (_folder, store) = store();
    let note = crate::note::Note { text: "Dark".into(), part: "Lamps".into(), ..Default::default() };
    store.create("Town", &note, chrono::Local::now()).unwrap();
    assert_eq!(store.parts("Town"), ["Lamps", "Shops"]);
    store.label_case("Town", "buy-a-loaf", &labels(None, Some("Lamps"))).unwrap();
    store.rename_part("Town", "Lamps", "Lights").unwrap();
    let parts: Vec<_> = store.cases_of("Town").into_iter().map(|it| it.about.part).collect();
    assert_eq!((parts, store.parts("Town")), (vec!["Lights".to_string(), "Lights".into()], vec!["Lights".to_string()]));
    assert_eq!(store.case_types("Town"), ["Quest"]);
}
