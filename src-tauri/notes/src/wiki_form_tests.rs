use super::*;
use crate::wiki_check::mistakes;

pub const WINDMILL: &str = "# The windmill
Page: windmill
Kind: Things to build
Version: 0.5.283
Where: Harbour, Old Street
Changed: Ana buys flour now
Picture: windmill.jpg: Built, with its sails up

You build a windmill on the hill and grind your grain in it overnight.

## How you come across it
Ana talks about it on a windy day, with what it needs and where that is.

## How it goes
- Find the planks [id: planks]
There: `go windmill planks`
See: They lie in a heap you can pick up
- Fill it with grain and let the sails go [id: sails]
See: The sails turn

## What it gives you
Flour to bake with. [[ana|Ana]] pays twice as much for it as for grain.

## Quick actions
- Go to it
There: `go windmill`
- Give me all it needs
There: `go windmill`
Do: `windmill bring`
- Skip to a night's grinding
There: `go windmill`
Do: `windmill built`
Do: `windmill grain`
Do: `windmill night`
- Start it over
Sure: What you've built will be gone. Start over?
Do: `windmill reset`

## Leads to
- [[baking]]: flour goes in your own bread
";

#[test]
fn a_page_is_read_as_it_was_asked_for() {
    assert_eq!(mistakes(WINDMILL), []);
    let page = read(WINDMILL);
    assert_eq!(
        [&page.name, &page.title, &page.kind, &page.version, &page.place, &page.changed],
        ["windmill", "The windmill", "Things to build", "0.5.283", "Harbour, Old Street", "Ana buys flour now"]
    );
    let picture = Picture { file: "windmill.jpg".into(), words: "Built, with its sails up".into() };
    assert_eq!((page.pictures.as_slice(), page.links.join(" ").as_str()), (&[picture][..], "ana baking"));
    assert!(page.about.starts_with("You build a windmill") && page.about.ends_with("overnight."));
    let names: Vec<_> = page.sections.iter().map(|it| (it.name.as_str(), it.what)).collect();
    let words = What::Words;
    assert_eq!(
        names,
        [
            ("How you come across it", words),
            ("How it goes", What::Steps),
            ("What it gives you", words),
            ("Quick actions", What::Actions),
            ("Leads to", What::Leads)
        ]
    );
    let steps = &page.sections[1].steps[0].steps;
    assert_eq!(steps.iter().map(|step| step.key.as_str()).collect::<Vec<_>>(), ["planks", "sails"]);
    assert_eq!(steps[0].parts.len(), 2);
    assert_eq!(page.actions().map(|it| it.does.len()).collect::<Vec<_>>(), [1, 2, 4, 1]);
    assert!(page.has_steps() && !page.is_dead_end());
}

#[test]
fn a_page_can_leave_out_nearly_everything() {
    let page = read("# Ana\n\nPage: Ana the baker\n**Kind:** People");
    assert_eq!((page.name.as_str(), page.kind.as_str()), ("ana-the-baker", "People"));
    assert!(page.is_dead_end() && !page.has_steps() && page.about.is_empty() && page.sections.is_empty());
    assert!(read("# A\nPage: a\nKind: b\n## Leads to\n\n").is_dead_end());
    // What stands further down isn't about the page.
    let page = read(
        "# A\nPage: a\nKind: b\nHe's at home.\nWhere: nobody knows\n\n```\n## Not a heading\n```\n### Small\nMore\n## Next\nMore",
    );
    assert_eq!((page.place.as_str(), page.sections.len()), ("", 1));
    assert!(page.about.starts_with("He's at home.\nWhere:") && page.about.ends_with("### Small\nMore"));
}

#[test]
fn a_pictures_name_goes_to_its_ending() {
    let said = |words: &str| {
        let it = picture(words);
        (it.file, it.words)
    };
    for (words, file, shows) in [
        ("a.jpg: Built: at last", "a.jpg", "Built: at last"),
        (r"C:\shots\the well.PNG: At night", r"C:\shots\the well.PNG", "At night"),
        ("`a.png`: **Built**", "a.png", "Built"),
        ("a.jpg.webp", "a.jpg.webp", ""),
        ("the windmill", "", "the windmill"),
    ] {
        assert_eq!(said(words), (file.into(), shows.into()), "{words}");
    }
}
