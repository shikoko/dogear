//! The pictures of a test plan's steps, as an agent sees them.

use super::*;
use crate::plan_pictures::Shot;

fn png() -> Vec<u8> {
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(3200, 1800, image::Rgb([9, 90, 200]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    png.into_inner()
}

#[test]
fn the_pictures_of_a_plan_are_shown_by_their_paths() {
    let mut agent = Agent::new();
    agent.note("Town", "The bench", 0.0);
    let plan = "# Rain\nBranch: rain\n\n- Look at the lamps [id: lamps]\n  Picture:\n";
    assert!(agent.call("send_plan", json!({ "project": "Town", "plan": plan })).0);
    let folder = agent.folder.path().join("Town").join("plans").join("rain.pictures");
    let see = |with: Value| agent.call("see_pictures", with);
    let (worked, why) = see(json!({ "note": folder }));
    assert!(!worked && why.contains("has no pictures"), "{why}");

    for minute in 0..10 {
        let shot = Shot { step: "lamps".into(), after: 1, words: "Look at the lamps".into(), ..Shot::default() };
        let at = Local::now() + TimeDelta::minutes(minute);
        agent.store.add_picture("Town", "rain", shot, (&png(), None), at).unwrap();
    }
    let (_, told) = agent.call("read_results", json!({ "project": "Town" }));
    let paths: Vec<_> =
        told.lines().filter_map(|line| line.trim().strip_prefix("Picture \"Look at the lamps\": ")).collect();
    assert!(paths.len() == 10 && told.contains("`see_pictures` takes their paths"), "{told}");
    let (worked, said) = see(json!({ "note": paths[2] }));
    let name = std::path::Path::new(paths[2]).file_name().unwrap().to_str().unwrap();
    assert_eq!((worked, said), (true, format!("{name}:")));
    assert!(see(json!({ "note": folder })).0);
    assert!(see(json!({ "note": folder, "pictures": [paths[1], name] })).0);
    let (worked, why) = see(json!({ "note": folder, "pictures": paths }));
    assert!(!worked && why.contains("up to 8"), "{why}");
    for odd in ["../rain.md", "rain.md", "note.json"] {
        let (worked, why) = see(json!({ "note": folder, "pictures": [odd] }));
        assert!(!worked && why.contains("no picture called"), "{why}");
    }
}
