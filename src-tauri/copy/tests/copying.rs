//! Copies made-up notes to the real server, which runs on this computer (cloud/tests/serve.ts), and works on them there
//! as an AI does. It needs Node, and the server from `npm run cloud:build`. Without the server there's nothing to test.

#![allow(clippy::unwrap_used, reason = "a test may stop where it fails")]

use std::fs;
use std::io::Write;

use chrono::Local;
use dogear_copy::cloudflare::Cloudflare;
use dogear_copy::round::{Copying, Standing};
use dogear_copy::turn_off;
use dogear_copy::update::{Place, Updated};
use dogear_copy::version::version;
use dogear_copy::what::{Amount, amounts, parcels};
use dogear_notes::films::{FilmAnswer, NewFilm};
use dogear_notes::note::{Note, Status};
use dogear_notes::on_pc::{self, Git, OnPc};
use dogear_notes::plan_answers::Verdict;
use dogear_notes::runs::{Run, State};
use dogear_notes::settings::Settings;
use dogear_notes::store::Store;
use serde_json::json;

mod there;
use there::{There, picture, send};

struct Here {
    folder: tempfile::TempDir,
    store: Store,
}

impl Here {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().into());
        Self { folder, store }
    }

    fn note(&self, project: &str, text: &str) -> String {
        let note = Note { text: text.into(), picture: "picture.png".into(), ..Note::default() };
        let listed = self.store.create(project, &note, Local::now()).unwrap();
        picture(&listed.folder.join("picture.png"), 1);
        listed.id
    }

    fn status(&self, id: &str) -> (Status, bool) {
        let note = self.store.one("Town", id).unwrap().note;
        (note.status, note.unread)
    }

    fn round(&self, copying: &mut Copying, projects: &[&str]) -> Standing {
        let projects: Vec<_> = projects.iter().map(ToString::to_string).collect();
        copying.round(&self.store, &Settings::default(), &projects, &[], &mut |_| true).unwrap()
    }
}

#[test]
fn only_what_you_turned_on_goes_there_and_answers_come_back() {
    let Some(mut there) = There::start() else { return };
    let here = Here::new();
    let (door, lamp) = (here.note("Town", "The door is stuck"), here.note("Town", "The lamp is too bright"));
    here.note("Diary", "Nobody's business");
    let mut copying = there.copying();

    assert_eq!(here.round(&mut copying, &[]).used, 0);
    let first = here.round(&mut copying, &["Town"]);
    let list = there.ai("list_notes", &json!({}));
    assert!(list.contains("The door is stuck") && !list.contains("Diary") && !list.contains("Nobody"), "{list}");
    let sizes: u64 = [&door, &lamp]
        .iter()
        .map(|id| fs::metadata(here.store.folder("Town", id).unwrap().join("picture.png")).unwrap().len())
        .sum();
    // The pictures as they are, and smaller ones to look at.
    assert!(first.used > sizes && first.used < sizes * 2 && first.waiting == 0, "{first:?} {sizes}");
    assert_eq!(first.asked, None);

    for id in [&door, &lamp] {
        there.ai("read_note", &json!({ "note": format!("Town/{id}") }));
    }
    let read = here.round(&mut copying, &["Town"]);
    assert_eq!((here.status(&door), here.status(&lamp)), ((Status::Claude, false), (Status::Claude, false)));
    assert_eq!((read.used, read.asked.unwrap().by.contains("Claude")), (first.used, true));

    // It answers both, and you've said more about one of them since.
    here.store.add("Town", &lamp, "Only at night", Local::now()).unwrap();
    let after = here.folder.path().join("after.png");
    picture(&after, 2);
    let name = send(&mut there, &after);
    let fixed = |id: &str| json!({ "note": format!("Town/{id}"), "fix": "Put right", "after_picture": name });
    there.ai("ready_to_check", &json!({ "notes": [fixed(&door)] }));
    let name = send(&mut there, &after);
    let fixed = json!({ "note": format!("Town/{lamp}"), "fix": "Darker", "after_picture": name });
    there.ai("ready_to_check", &json!({ "notes": [fixed] }));
    let answered = here.round(&mut copying, &["Town"]);
    assert_eq!((here.status(&door), here.status(&lamp)), ((Status::Check, false), (Status::Claude, true)));
    let folder = here.store.folder("Town", &door).unwrap();
    assert_eq!(fs::read(folder.join("fix.png")).unwrap(), fs::read(&after).unwrap());
    assert!(!here.folder.path().join(".from-the-cloud").exists());
    // The picture for the note that's yours again is gone, and the other one is there once, and smaller.
    let size = fs::metadata(&after).unwrap().len();
    assert!(answered.used > first.used + size && answered.used < first.used + size * 2, "{answered:?} {first:?}");
    assert!(there.ai("list_notes", &json!({})).contains(&lamp));
    assert!(there.ai("read_note", &json!({ "note": format!("Town/{lamp}") })).contains("Only at night"));

    // Fixed is gone from there, and so is a project that's turned off.
    here.store.close("Town", &door).unwrap();
    let left = here.round(&mut copying, &["Town"]);
    assert_eq!(left.used, first.used / 2);
    assert_eq!(here.round(&mut copying, &[]).used, 0);
    assert_eq!(there.ai("list_notes", &json!({})), "There are no notes to do.");
}

#[test]
fn a_picture_of_several_fixes_is_sent_once_and_every_note_has_it() {
    let Some(mut there) = There::start() else { return };
    let here = Here::new();
    let notes = ["The door is stuck", "The door is green", "The door creaks"].map(|text| here.note("Town", text));
    let mut copying = there.copying();
    let first = here.round(&mut copying, &["Town"]);
    let after = here.folder.path().join("after.png");
    picture(&after, 2);
    let name = send(&mut there, &after);
    let fixed = |id: &String| json!({ "note": format!("Town/{id}"), "fix": "Another door", "after_picture": name });
    there.ai("ready_to_check", &json!({ "notes": notes[..2].iter().map(fixed).collect::<Vec<_>>() }));
    let answered = here.round(&mut copying, &["Town"]);
    let has = |id: &String| fs::read(here.store.folder("Town", id).unwrap().join("fix.png")).ok();
    let picture = fs::read(&after).ok();
    assert_eq!((has(&notes[0]), has(&notes[1]), has(&notes[2])), (picture.clone(), picture.clone(), None));

    // One is fixed, and the picture is still there for another.
    here.store.close("Town", &notes[0]).unwrap();
    here.round(&mut copying, &["Town"]);
    there.ai("ready_to_check", &json!({ "notes": [fixed(&notes[2])] }));
    let last = here.round(&mut copying, &["Town"]);
    assert_eq!(has(&notes[2]), picture);
    // The fixed note took its own picture and a small copy of this one with it, and the third note has another small one.
    assert_eq!(last.used + first.used / 3, answered.used);
}

#[test]
fn how_a_plans_command_went_is_there_without_all_it_printed() {
    let Some(mut there) = There::start() else { return };
    let here = Here::new();
    let plan =
        here.store.add_plan("Town", "# Rain\n\n- Build [id: build]\n  Run: npm run build", Local::now()).unwrap();
    let run = Run { step: "build".into(), command: "npm run build".into(), ..Run::default() };
    let (run, mut file) = here.store.start_run("Town", &plan.name, run).unwrap();
    let lines: Vec<_> = (1..=100).map(|it| format!("line {it}")).collect();
    file.write_all(lines.join("\n").as_bytes()).unwrap();
    let failed = Run { state: State::Failed, code: Some(2), lines: 100, errors: vec![40], ..run };
    here.store.end_run("Town", &plan.name, &failed).unwrap();

    here.round(&mut there.copying(), &["Town"]);
    let results = there.ai("read_results", &json!({ "project": "Town", "plan": plan.name }));
    assert!(results.contains("`npm run build` failed after 0 s, with code 2"), "{results}");
    assert!(results.contains("line 40: line 40") && results.contains("line 100"), "{results}");
    assert!(results.contains("All of it is on the person's PC.") && !results.contains("line 50"), "{results}");
}

#[test]
fn whats_on_this_computer_is_there_only_for_what_you_turned_on() {
    let Some(mut there) = There::start() else { return };
    let here = Here::new();
    here.note("Town", "The door is stuck");
    let on_pc = |branch: &str| {
        let git =
            Git { branch: branch.into(), uncommitted: 1, files: vec!["lamps.txt (new)".into()], ..Git::default() };
        OnPc { at: Some(Local::now().fixed_offset()), folder: "D:\\Town".into(), git: Some(git), ..OnPc::default() }
    };
    let keep = |town: OnPc| {
        let all = [("Town".to_string(), town), ("Diary".to_string(), on_pc("my-diary"))];
        on_pc::save(here.folder.path(), &all.into()).unwrap();
    };
    keep(on_pc("rain"));
    let mut copying = there.copying();
    here.round(&mut copying, &["Town"]);
    let ask = |there: &mut There| there.ai("read_pc", &json!({ "project": "Town" }));
    let said = ask(&mut there);
    assert!(said.contains("read just now") && said.contains("`rain`") && said.contains("lamps.txt"), "{said}");
    let paths = copying.server.have().unwrap();
    assert!(paths.contains_key("Town/pc.json") && !paths.contains_key("Diary/pc.json"), "{paths:?}");
    keep(on_pc("snow"));
    here.round(&mut copying, &["Town"]);
    assert!(ask(&mut there).contains("`snow`"));
    here.round(&mut copying, &[]);
    assert!(copying.server.have().unwrap().is_empty());
}

#[test]
fn what_you_said_before_a_plan_changed_can_be_read_there() {
    let Some(mut there) = There::start() else { return };
    let here = Here::new();
    let plan = |version: &str| format!("# Rain\nBranch: rain\nVersion: {version}\n\n- Look up [id: up]\n- Too loud?\n");
    here.store.add_plan("Town", &plan("0.4"), Local::now()).unwrap();
    let answer = |key: &str, text: &str| {
        here.store.answer_step("Town", "rain", key, Some((Verdict::Done, text)), true).unwrap();
    };
    answer("up", "");
    let mut copying = there.copying();
    here.round(&mut copying, &["Town"]);
    // You go on testing while the AI there gives the plan another version. What's kept here is what counts.
    answer("too loud?", "A bit");
    there.ai("send_plan", &json!({ "project": "Town", "plan": plan("0.5") }));
    here.round(&mut copying, &["Town"]);
    assert_eq!(here.store.earlier("Town", "rain").len(), 1);
    let then = there.ai("read_results", &json!({ "project": "Town", "plan": "rain", "earlier": 1 }));
    assert!(then.contains("- Done: Look up [id: up]") && then.contains("My answer: A bit"), "{then}");
}

/// An MP4, as far as Dogear looks at one.
fn film(made: &str) -> Vec<u8> {
    let part =
        |name: &str, inside: &[u8]| [&(inside.len() as u32 + 8).to_be_bytes()[..], name.as_bytes(), inside].concat();
    let about = [&b".....avc1......avcC"[..], &[1, 100, 0, 40]].concat();
    [part("ftyp", b"isomavc1"), part("mdat", made.as_bytes()), part("moov", &about)].concat()
}

/// An AI sends it. Gives the name that the film has in the cloud.
fn send_film(there: &mut There, title: &str, made: &str) -> String {
    let bytes = film(made);
    let words = there.ai("send_files", &json!({ "files": [{ "name": "jump.mp4", "size": bytes.len() }] }));
    let link = words.split('"').find(|it| it.starts_with("http")).unwrap().to_string();
    let name = words.split('`').find(|it| it.ends_with("jump.mp4")).unwrap().to_string();
    assert!(reqwest::blocking::Client::new().put(link).body(bytes).send().unwrap().status().is_success());
    let film = json!({ "title": title, "look": "Do the paws slide?", "video": name });
    there.ai("send_films", &json!({ "project": "Town", "films": [film] }))
}

#[test]
fn what_an_ai_did_is_done_here_once_also_if_the_rest_goes_wrong() {
    let Some(mut there) = There::start() else { return };
    let here = Here::new();
    here.note("Town", "The door is stuck");
    here.round(&mut there.copying(), &["Town"]);
    for (version, steps) in [("0.4", "- Look up [id: up]"), ("0.5", "- Look up [id: up]\n- Look down [id: down]")] {
        let plan = format!("# Rain\nBranch: rain\nVersion: {version}\n\n{steps}\n");
        there.ai("send_plan", &json!({ "project": "Town", "plan": plan }));
    }
    send_film(&mut there, "The dog jumps", "one");
    send_film(&mut there, "The dog jumps", "two");
    send_film(&mut there, "Snow", "white");
    // There's something in the way of the last one, so the server doesn't hear that the others are done.
    let snow = here.folder.path().join("Town/films/snow");
    fs::create_dir_all(snow.parent().unwrap()).unwrap();
    fs::write(&snow, "").unwrap();
    let settings = Settings::default();
    let round = || there.copying().round(&here.store, &settings, &["Town".into()], &[], &mut |_| true);
    assert!(round().is_err());
    fs::remove_file(&snow).unwrap();
    here.store.answer_step("Town", "rain", "down", Some((Verdict::Done, "A bit")), true).unwrap();
    round().unwrap();
    let film = |name: &str| here.store.film("Town", name).unwrap().version();
    assert_eq!((film("the-dog-jumps"), film("snow")), (2, 1));
    let plan = here.store.plan("Town", "rain").unwrap();
    assert!(plan.answers.contains_key("down") && here.store.earlier("Town", "rain").is_empty());
}

#[test]
fn a_film_that_an_ai_sends_there_comes_here_and_what_you_say_goes_back() {
    let Some(mut there) = There::start() else { return };
    let here = Here::new();
    here.note("Town", "The door is stuck");
    let mut copying = there.copying();
    here.round(&mut copying, &["Town"]);
    let mut send = |there: &mut There, made: &str| {
        let said = send_film(there, "The dog jumps", made);
        here.round(&mut copying, &["Town"]);
        said
    };
    assert!(send(&mut there, "one").contains("- `the-dog-jumps`"));
    let one = here.store.film("Town", "the-dog-jumps").unwrap();
    assert_eq!(fs::read(one.folder.join("1.mp4")).unwrap(), film("one"));
    here.store.answer_film("Town", "the-dog-jumps", 1, Some(FilmAnswer::Right)).unwrap();
    assert!(send(&mut there, "two").contains("version 2"));
    assert_eq!(fs::read(one.folder.join("1.mp4")).unwrap(), film("one"));
    assert_eq!(fs::read(one.folder.join("2.mp4")).unwrap(), film("two"));
    let read = there.ai("read_films", &json!({ "project": "Town" }));
    assert!(read.contains("Version 2, sent at") && read.contains("looks right**"), "{read}");
    // The films themselves aren't kept there.
    let have = there.server().have().unwrap();
    let films: Vec<_> = have.keys().filter(|path| path.contains("/films/")).collect();
    assert_eq!(films, ["Town/films/the-dog-jumps/film.json"]);
}

#[test]
fn what_you_say_about_a_film_goes_there_after_your_notes_on_it() {
    let here = Here::new();
    let video = here.folder.path().join("jump.mp4");
    fs::write(&video, film("one")).unwrap();
    let video = video.display().to_string();
    let new = NewFilm { title: "The dog jumps".into(), look: "The paws".into(), video, film: String::new() };
    here.store.add_film("Town", new, Local::now()).unwrap();
    here.note("Town", "The paws slide");
    let parcels = parcels(&here.store, &Settings::default(), &["Town".into()], &[]);
    let has = |name: &str| parcels.iter().position(|it| it.items.iter().any(|item| item.path.ends_with(name))).unwrap();
    assert!(has("note.json") < has("film.json"));
}

#[test]
fn a_dogear_that_was_closed_sends_nothing_twice() {
    let Some(there) = There::start() else { return };
    let here = Here::new();
    here.note("Town", "The door is stuck");
    let used = here.round(&mut there.copying(), &["Town"]).used;
    let mut sent = Vec::new();
    let mut again = there.copying();
    let standing = again
        .round(&here.store, &Settings::default(), &["Town".into()], &[], &mut |left| {
            sent.push(left);
            true
        })
        .unwrap();
    assert_eq!((standing.used, sent), (used, vec![0]));
}

#[test]
fn what_doesnt_fit_waits_and_the_rest_goes() {
    let Some(mut there) = There::start() else { return };
    let here = Here::new();
    here.note("Town", "The door is stuck");
    let big = here.note("Town", "The whole evening");
    let clip = here.store.folder("Town", &big).unwrap().join("clip.mp4");
    // It takes no room on the disk.
    fs::File::create(clip).unwrap().set_len(9_100_000_000).unwrap();
    here.store.change("Town", &big, |note| note.clip = "clip.mp4".into()).unwrap();
    let standing = here.round(&mut there.copying(), &["Town"]);
    assert_eq!(standing.waiting, 1);
    let list = there.ai("list_notes", &json!({}));
    assert!(list.contains("The door is stuck") && !list.contains("evening"), "{list}");
    let town = amounts(&here.store).remove("Town").unwrap();
    assert!(town.notes == 2 && town.size > 9_100_000_000, "{town:?}");
    assert_ne!(town, Amount::default());
}

#[test]
fn it_sets_itself_up_and_takes_everything_away_again() {
    let Some(mut there) = There::start() else { return };
    let api = there.place("api").to_string();
    let wrong = Cloudflare::at(&api, "not-the-key").unwrap().set_up(&mut |_| ()).err().unwrap();
    assert!(wrong.to_string().contains("doesn't take this key"), "{wrong}");
    let cloudflare = Cloudflare::at(&api, &format!(" {}\n", there.place("key"))).unwrap();

    // If something goes wrong halfway, nothing is left behind.
    there.say(&json!({ "fail": "/scripts/" }));
    assert!(cloudflare.set_up(&mut |_| ()).is_err());
    let empty = there.say(&json!({ "fail": "" }));
    assert_eq!((&empty["buckets"], &empty["servers"]), (&json!([]), &json!([])), "{empty}");

    let mut steps = Vec::new();
    let (made, secrets) = cloudflare.set_up(&mut |step| steps.push(step.to_string())).unwrap();
    assert_eq!(steps.len(), 3);
    let state = there.say(&json!({}));
    assert_eq!((&state["buckets"], &state["servers"]), (&json!([made.name]), &json!([made.name])), "{state}");
    assert!(made.address.starts_with(&format!("{api}/{}.notes-", made.name)), "{}", made.address);
    let server = || secrets.server(&made).unwrap();
    let news = server().news().unwrap();
    assert_eq!((news.used, news.version), (0, version()));
    // Files go to the storage with links that the server signs with the same key.
    let here = Here::new();
    here.note("Town", "The door is stuck");
    assert!(here.round(&mut Copying::new(server()), &["Town"]).used > 0);

    cloudflare.update(&made, &secrets).unwrap();
    let server = server();
    // Without its key, the server can still delete the notes.
    let without = Cloudflare::at(&api, "deleted").unwrap();
    let left = turn_off(&server, &without, &made).unwrap();
    assert!(left.contains(&made.name) && server.news().unwrap().used == 0, "{left}");
    assert_eq!(turn_off(&server, &cloudflare, &made).unwrap(), "");
    // Again, as if you had deleted it there yourself.
    assert_eq!(turn_off(&server, &cloudflare, &made).unwrap(), "");
    assert!(turn_off(&server, &without, &made).unwrap().contains("Delete it in your Cloudflare account"));
    let state = there.say(&json!({}));
    assert_eq!((&state["buckets"], &state["signIns"], &state["servers"]), (&json!([]), &json!([]), &json!([])));
}

#[test]
fn github_puts_a_newer_server_there_and_the_rest_stays() {
    let Some(mut there) = There::start() else { return };
    let api = there.place("api").to_string();
    let cloudflare = Cloudflare::at(&api, there.place("key")).unwrap();
    let (made, secrets) = cloudflare.set_up(&mut |_| ()).unwrap();
    let here = Here::new();
    here.note("Town", "The door is stuck");
    let server = || secrets.server(&made).unwrap();
    here.round(&mut Copying::new(server()), &["Town"]);
    let (news, have, given) = (server().news().unwrap(), server().have().unwrap(), there.say(&json!({})));
    assert_eq!(have.len(), 4, "{have:?}");

    let place = Place::find(&format!("https://dash.example/{}/view/{}/production", there.place("account"), made.name));
    let place = place.unwrap();
    // One from before versions had a time.
    there.say(&json!({ "version": "abcdef012345" }));
    assert_eq!(cloudflare.update_at(&place).unwrap(), Updated::Yes);
    let now = server().news().unwrap();
    assert_eq!((now.version, now.used, now.revision), (version(), news.used, news.revision));
    assert_eq!(server().have().unwrap(), have);
    // It has all that Dogear gives it, and the same.
    assert_eq!(there.say(&json!({}))["metadata"]["bindings"], given["metadata"]["bindings"]);

    // A newer one stays, and so does one that lacks something.
    there.say(&json!({ "version": "99999999999-abcdef012345" }));
    assert_eq!(cloudflare.update_at(&place).unwrap(), Updated::No);
    there.say(&json!({ "version": "abcdef012345", "without": "FILES_ID" }));
    let problem = cloudflare.update_at(&place).unwrap_err().to_string();
    assert!(problem.contains("only Dogear can give it"), "{problem}");
    let problem = Cloudflare::at(&api, "another").unwrap().update_at(&place).unwrap_err().to_string();
    assert!(problem.contains("doesn't take this key"), "{problem}");
    turn_off(&server(), &cloudflare, &made).unwrap();
    let problem = cloudflare.update_at(&place).unwrap_err().to_string();
    assert!(problem.contains("no such server"), "{problem}");
}
