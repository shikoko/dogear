use super::*;
use std::thread;

fn pending(video: bool, no_clip: &str) -> Pending {
    Pending {
        number: 1,
        target: Target { hwnd: 0, pid: 0, exe: "a.exe".into(), title: "A".into() },
        pressed: Local::now(),
        project: Some("A".into()),
        video,
        kept: Kept { length: Duration::from_secs(10), ..Kept::default() },
        whole: None,
        told: Told::default(),
        no_clip: no_clip.into(),
        problem: "The picture failed.".into(),
        drawing: false,
        step: None,
        reading: false,
        wiki: None,
        page: None,
        choosing: false,
        went_on: false,
        still_to_come: false,
        offline: false,
    }
}

#[test]
fn an_image_says_nothing_about_a_clip() {
    let note = pending(false, TOO_SOON).note("Hi");
    assert_eq!((note.clip_seconds, note.problem.as_str()), (0.0, "The picture failed."));
}

#[test]
fn one_shortcut_switches_and_two_choose() {
    let after = |start: bool, wanted: Wanted| {
        let mut pending = pending(start, "");
        pending.want(wanted);
        pending.video
    };
    assert!(after(false, Wanted::Either) && !after(true, Wanted::Either));
    assert!(after(false, Wanted::Video) && after(true, Wanted::Video));
    assert!(!after(false, Wanted::Image) && !after(true, Wanted::Image));
    let mut unknown = Pending { project: None, ..pending(false, "") };
    unknown.want(Wanted::Either);
    assert!(!unknown.video);
}

#[test]
fn a_note_at_a_step_goes_to_the_plans_project() {
    let on = OnStep { project: "Town".into(), plan: "rain".into(), key: "look".into(), ..OnStep::default() };
    let on = OnStep { place: "Step 2 of 5".into(), page: "puddles".into(), ..on };
    let mut pending = Pending { project: None, step: Some(on), reading: true, ..pending(false, "") };
    pending.write(true);
    pending.want(Wanted::Video);
    let view = pending.view(&Settings::default());
    assert!(!pending.video && !pending.reading && view.back);
    assert_eq!((view.project.as_deref(), view.step.as_str()), (Some("Town"), "Step 2 of 5"));
    let named = Settings { names: [("Town".into(), "Lantern Town".into())].into(), ..Settings::default() };
    assert_eq!((pending.view(&named).project.as_deref(), pending.goes_to()), (Some("Lantern Town"), Some("Town")));
    let note = pending.note("Dry");
    assert_eq!((note.plan.as_str(), note.step.as_str(), note.page.as_str()), ("rain", "look", "puddles"));
    pending.want(Wanted::Plan);
    assert!(!pending.view(&Settings::default()).aside, "what's wrong at a step is about it");
}

#[test]
fn a_note_can_be_about_something_else_than_the_step() {
    let on = OnStep { project: "Town".into(), plan: "rain".into(), key: "look".into(), ..OnStep::default() };
    let on = OnStep { place: "Step 2 of 5".into(), ..on };
    let mut pending = Pending { project: Some("Town".into()), step: Some(on), ..pending(false, "") };
    let about = |pending: &Pending| {
        let note = pending.note("Dry");
        (pending.goes_to().unwrap().to_string(), note.plan, note.step)
    };
    assert_eq!(about(&pending), ("Town".into(), "rain".into(), "look".into()));
    pending.want(Wanted::Plan);
    assert_eq!(about(&pending), ("Town".into(), "rain".into(), String::new()));
    let view = pending.view(&Settings::default());
    assert!(view.aside && view.step == "Step 2 of 5" && !view.wrong);
    // Over another app it's that one's.
    pending.project = Some("Paint".into());
    assert_eq!(about(&pending), ("Paint".into(), String::new(), String::new()));
    pending.want(Wanted::Plan);
    assert_eq!(about(&pending), ("Town".into(), "rain".into(), "look".into()));
}

#[test]
fn a_note_from_the_wiki_belongs_to_the_page_that_was_open() {
    let on = OnWiki { project: "Town".into(), page: "well".into(), area: String::new() };
    let mut pending = Pending { wiki: Some(on), reading: true, ..pending(false, "") };
    assert_eq!(pending.showing(), Some(Wanted::Wiki));
    pending.write_on_page();
    let of = |pending: &Pending| (pending.goes_to().unwrap().to_string(), pending.note("Dry").page);
    assert_eq!((pending.showing(), of(&pending)), (None, ("Town".into(), "well".into())));
    assert!(pending.view(&Settings::default()).back);
    // On no page it's about the app that's under the box.
    pending.page = None;
    assert_eq!(of(&pending), ("A".into(), String::new()));
    pending.project = None;
    assert_eq!(of(&pending), ("Town".into(), String::new()));
    pending.want(Wanted::Wiki);
    assert!(pending.choosing && !pending.video);
    pending.want(Wanted::Wiki);
    assert!(!pending.choosing);
}

#[test]
fn a_plans_page_isnt_about_another_app() {
    let on = OnStep { project: "Town".into(), plan: "rain".into(), key: "look".into(), ..OnStep::default() };
    let on = OnStep { place: "Step 2 of 5".into(), page: "puddles".into(), aside: true, ..on };
    let page = on.its_page();
    let mut pending = Pending { project: Some("Paint".into()), step: Some(on), page, ..pending(false, "") };
    assert_eq!((pending.goes_to(), pending.note("Dry").page.as_str()), (Some("Paint"), ""));
    pending.want(Wanted::Plan);
    assert_eq!((pending.goes_to(), pending.note("Dry").page.as_str()), (Some("Town"), "puddles"));
    // What's noted on the way in the plan's own app belongs to the page too.
    pending.project = Some("Town".into());
    pending.want(Wanted::Plan);
    assert_eq!((pending.note("Dry").step.as_str(), pending.note("Dry").page.as_str()), ("", "puddles"));
}

#[test]
fn the_note_box_names_the_shortcut_that_switches() {
    let shown = |video: bool, settings: &Settings| {
        let view = pending(video, "").view(settings);
        (view.shortcut, view.again)
    };
    let one = Settings::default();
    assert_eq!((shown(false, &one), shown(true, &one)), (("Alt+Q".into(), true), ("Alt+Q".into(), true)));
    let two = Settings { video_shortcut: "Alt+W".into(), ..one };
    assert_eq!((shown(false, &two), shown(true, &two)), (("Alt+W".into(), false), ("Alt+Q".into(), false)));
}

#[test]
fn a_video_goes_on_after_the_shortcut() {
    let after = |seconds| {
        let mut pending = pending(true, "");
        pending.whole = Some(thread::spawn(move || (Vec::new(), Duration::from_secs(seconds))));
        let kept = pending.finished();
        (kept.length.as_secs(), kept.after.as_secs())
    };
    assert_eq!(after(13), (13, 3));
    assert_eq!(after(0), (10, 0));
}

#[test]
fn what_is_said_about_a_fix_has_how_fast_the_app_ran_too() {
    let place = [("gpuMs".to_string(), 15.6.into()), ("level".to_string(), "Town".into())].into_iter().collect();
    let mut pending = Pending { told: Told { place, ..Told::default() }, ..pending(false, "") };
    assert_eq!(pending.so_far().performance.in_words(), "GPU 15.6 ms");
    assert_eq!(pending.note("Slow").place.len(), 2);
}

#[test]
fn a_short_video_says_why() {
    let after = |ms| cut_short(Duration::from_millis(ms), Duration::from_secs(10));
    assert_eq!((after(10_000).as_str(), after(9_200).as_str(), after(300).as_str()), ("", "", TOO_SOON));
    assert!(after(2_080).contains("for 2 seconds,") && after(1_000).contains("for 1 second,"));
}

#[test]
fn a_video_says_why_it_has_no_clip() {
    assert_eq!(pending(true, "").note("Hi").clip_seconds, 10.0);
    assert_eq!(pending(true, TOO_SOON).note("Hi").problem, format!("{TOO_SOON} The picture failed."));
}
