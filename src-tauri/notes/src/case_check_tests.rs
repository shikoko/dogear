use super::*;
use crate::case_sets::tests::BREAD;

fn pages(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

fn lines(text: &str, names: &[&str]) -> Vec<(usize, String)> {
    mistakes(text, &pages(names)).into_iter().map(|it| (it.line, it.words)).collect()
}

#[test]
fn a_good_one_has_none() {
    assert_eq!(lines(BREAD, &["bakery", "ana"]), []);
    assert_eq!(lines("# A\nCase: a\nType: Quest\nPart: Shops\n\n- Look\n", &[]), []);
}

#[test]
fn every_mistake_is_found_with_its_line() {
    let text = "# A\nCase: a b?\nType:\nPart: Shops\nPart: Shops\nPage: oven\n\nIt's for\n\n- Look [note: 1 a]\n- Stop: Tell me\n\n\
                ## More\n- Run: git pull\n- Go: `go bakery`\n";
    let found = lines(text, &["bakery"]);
    for (line, words) in [
        (2, "only letters, digits and dashes"),
        (3, "nothing after \"Type:\""),
        (5, "a second \"Part:\""),
        (6, "no page called `oven`"),
        (8, "End this sentence"),
        (10, "no `[note: …]`"),
        (11, "no stops"),
        (13, "no headings"),
        (14, "Start the step with what it's for"),
        (15, "There: go bakery"),
    ] {
        assert!(found.iter().any(|(at, said)| *at == line && said.contains(words)), "{line} {words}\n{found:#?}");
    }
}

#[test]
fn what_it_needs_is_said() {
    let found = lines("# A\n\nWords.\n", &["bakery"]);
    for words in ["\"Case:\"", "\"Type:\"", "\"Part:\"", "which page of the wiki", "There are no steps"] {
        assert!(found.iter().any(|(_, said)| said.contains(words)), "{words}\n{found:#?}");
    }
    assert!(lines("- Look\n", &[]).iter().any(|(at, said)| *at == 1 && said.contains("Start with what it's called")));
}
