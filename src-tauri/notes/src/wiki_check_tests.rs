use super::*;

fn wrong(text: &str) -> Vec<(usize, String)> {
    mistakes(text).into_iter().map(|it| (it.line, it.words)).collect()
}

#[test]
fn every_mistake_has_its_line() {
    let text = "# Rain\nKind: Weather\nVersion: the new one\nPicture: rain\nKind: Water\n\nIt [[falls.\n\n## Good to know\n\n\
                ## How it goes\n- Look up: `go 1 2`\nWait:\n\n## Quick actions\n- Rain\nDo: Rain\n\n## Leads to\n\n## More\n```\ncode";
    let found = wrong(text);
    let lines: Vec<_> = found.iter().map(|(line, _)| *line).collect();
    assert_eq!(lines, [2, 3, 4, 5, 7, 9, 12, 13, 16, 17, 23], "{found:#?}");
    assert!(found[0].1.contains("`Page: windmill`"));
    assert!(found[5].1.contains("nothing under \"Good to know\""));
}

#[test]
fn what_every_page_needs_is_asked_for() {
    let found = wrong("It rains.");
    assert_eq!(found.len(), 3, "{found:#?}");
    assert!(found[0].1.contains("title"));
    assert_eq!(wrong("# Rain\nPage: con\nKind: Weather").len(), 1);
    assert_eq!(wrong("# Rain\nPage: rain\nKind: Weather\n\nIt rains.").len(), 0);
    assert_eq!(wrong("# Rain\nPage: rain\nKind: Weather\n\n## How it goes\nIt rains.").len(), 1);
}
