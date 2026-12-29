use super::*;
use crate::plan::read;

#[test]
fn what_is_only_about_the_button_is_taken_out() {
    for (words, rest) in [
        ("Go to the top of the hill: press T (Go there)", "Go to the top of the hill"),
        ("Go to the baker (press T, Go there).", "Go to the baker."),
        ("Go to the baker and press T (Go there)", "Go to the baker"),
        ("Go to the baker with T (Go there), and look at the oven", "Go to the baker, and look at the oven"),
        ("Go to the baker. Press Go there. Look at the oven", "Go to the baker. Look at the oven"),
        ("Go to the baker (Go there) and look up", "Go to the baker and look up"),
        ("Go to the baker, then click the \"Go there\" button", "Go to the baker"),
        ("Go to the baker – Go there (T): `day`", "Go to the baker: `day`"),
        ("Go to the baker by pressing 1 or T (Go there)", "Go to the baker"),
    ] {
        assert_eq!(without(words).as_deref(), Some(rest), "{words}");
        assert!(names_it(words), "{words}");
    }
}

#[test]
fn other_words_stay() {
    for words in [
        "Go to the baker",
        "Go there",
        "Go there, and look at the oven",
        "Walk to the well, go there at night",
        "Press the button and go there",
        "Press the button, go there",
        "Press E to go there",
        "Open the map: press T",
        "Take the box with the key (go there at night)",
        "Use the lift. Go there with the bucket",
        "",
    ] {
        assert_eq!(without(words), None, "{words}");
        assert!(!names_it(words), "{words}");
    }
    // There's nothing to show without them.
    for words in ["Press T (Go there)", "Press Go there to visit the baker", "Press T to go there"] {
        assert!(without(words).is_none() && names_it(words), "{words}");
    }
}

#[test]
fn a_plan_from_before_is_shown_without_it_and_its_answers_stay() {
    let plan = read(
        "- Walk along the road\n  Do: Go to the top of the hill: press T (Go there)\n  There: go 1 2\n  Do: Press T (Go there)\n  \
         There: go 3 4\n  Do: Press T (Go there) twice\n- Go to the well: press T (Go there)\n  There: go well\n\
         - Look at the bench, press T (Go there) [note: 1 a, 2 b]\n- Try it: press T (Go there)",
    );
    let steps: Vec<_> = plan.steps().collect();
    let parts: Vec<_> = steps[0].parts.iter().map(|part| (part.what, part.text.as_str())).collect();
    assert_eq!(
        parts,
        [
            (What::Do, "Go to the top of the hill"),
            (What::There, ""),
            (What::There, ""),
            (What::Do, "Press T (Go there) twice")
        ]
    );
    let said: Vec<_> = steps[1..].iter().map(|step| (step.key.as_str(), step.text.as_str())).collect();
    assert_eq!(
        said,
        [
            ("go to the well: press t (go there)", "Go to the well"),
            ("look at the bench, press t (go there) [1 a]", "Look at the bench"),
            ("look at the bench, press t (go there) [2 b]", "Look at the bench"),
            // It has no button, so it can be about something else.
            ("try it: press t (go there)", "Try it: press T (Go there)"),
        ]
    );
}

#[test]
fn an_agent_is_told_to_leave_it_out() {
    let found = |text: &str| -> Vec<(usize, String)> {
        mentions(text, &read(text)).into_iter().map(|it| (it.line, it.words)).collect()
    };
    let all = found(
        "# Rain\nPress T (Go there) at each step.\n- Walk along the road [id: road] [again: press T (Go there) works now]\n  \
         Do: Go to the top of the hill: press T (Go there)\n  There: `go 1 2`\n  Do: Go to the baker, press T.\n  There: `go baker`\n  \
         Do: Press T to open the map\n  Do: Open the map: press T\n  See: You press T (Go there)\n- The bench: use Go there [note: 1 a, 2 b]\n\
         - Press Go there in the notebook [note: 3 c]\n- Press Go there in the notebook",
    );
    assert_eq!(all.iter().map(|it| it.0).collect::<Vec<_>>(), [4, 6, 11], "{all:#?}");
    assert!(all[0].1.ends_with("like \"Go to the top of the hill\"."), "{}", all[0].1);
    assert!(all[1].1.contains("T is its key"), "{}", all[1].1);
    assert_eq!(found("- Press T (Go there), and look\n  There: go 1 2").len(), 1);
}
