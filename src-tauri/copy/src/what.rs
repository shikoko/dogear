//! What goes to the cloud copy: the open notes, the test plans with their pictures and test runs, the test cases, the words of
//! the wiki's pages, what there is to know of the preview films, and what's on this computer (on_pc.rs), for the projects that
//! are turned on. Each note is sent as a whole, its files before its words, so that an AI never reads about a picture that
//! isn't there.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use dogear_notes::done::stand_in;
use dogear_notes::fix_files::inside;
use dogear_notes::mcp::cloud::small_name;
use dogear_notes::mcp::pictures;
use dogear_notes::note::Status;
use dogear_notes::on_pc;
use dogear_notes::settings::Settings;
use dogear_notes::shared::place::Place;
use dogear_notes::shared::words;
use dogear_notes::store::{Listed, Store};
use dogear_notes::wiki;
use serde_json::json;

/// A picture as small as this is shown to an AI as it is. The moments from a video are.
const SMALL: u64 = 1_000_000;

#[derive(Clone)]
pub enum What {
    Words(String),
    File(PathBuf),
    /// The picture with this name in the folder, made smaller.
    Smaller(PathBuf, String),
}

/// One file in the cloud copy.
#[derive(Clone)]
pub struct Item {
    /// The project, the note and the name, with a slash between them.
    pub path: String,
    /// Another one when it has changed.
    pub stamp: String,
    pub size: u64,
    pub what: What,
}

/// What's sent together.
pub struct Parcel {
    pub is_note: bool,
    pub items: Vec<Item>,
}

/// How much there is of a project.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Amount {
    pub notes: usize,
    pub size: u64,
}

impl Item {
    pub(crate) fn words(path: String, words: String) -> Self {
        Self { path, stamp: stand_in([words.as_str()]), size: 0, what: What::Words(words) }
    }
}

fn is_open(listed: &Listed) -> bool {
    listed.unreadable.is_empty() && listed.note.status != Status::Fixed
}

/// Everything, the newest notes first. Of the `shared` projects only what's about this PC.
pub fn parcels(store: &Store, settings: &Settings, projects: &[String], shared: &[String]) -> Vec<Parcel> {
    if projects.is_empty() {
        return Vec::new();
    }
    let mut words = vec![Item::words("settings.json".into(), names(settings, projects))];
    let on_pc = on_pc::all(store.root()).into_iter().filter(|(project, _)| projects.contains(project));
    words.extend(on_pc.filter_map(|(project, pc)| {
        Some(Item::words(format!("{project}/{}", on_pc::THERE), serde_json::to_string(&pc).ok()?))
    }));
    // Which pages you've read is only about you too. Your iPhone shows the others as new.
    words.extend(
        projects.iter().filter_map(|project| {
            Some(Item::words(format!("{project}/{}", wiki::READ), store.what_you_read(project)?))
        }),
    );
    let is_sent = |project: &String| projects.contains(project) && !shared.contains(project);
    // Each plan's are sent on their own, so that the words go whether there's room for those or not.
    let mut plan_pictures = Vec::new();
    for plan in store.plans().into_iter().filter(|plan| is_sent(&plan.project)) {
        let path = format!("{}/plans/{}", plan.project, plan.name);
        if let Ok(text) = fs::read_to_string(&plan.file) {
            words.push(Item::words(format!("{path}.md"), text));
            words.extend(store.answers_as_given(&plan).map(|answers| Item::words(format!("{path}.json"), answers)));
            let runs = store.runs_for_the_cloud(&plan.project, &plan.name);
            words.extend(runs.map(|runs| Item::words(format!("{path}.printed/runs.json"), runs)));
            let earlier = store.earlier(&plan.project, &plan.name).into_iter();
            words.extend(earlier.map(|it| Item::words(format!("{path}.earlier/{}.md", it.number), it.text)));
            let (folder, names) = store.pictures_to_send(&plan).unwrap_or_default();
            let items =
                names.iter().filter_map(|name| file(&folder, &format!("{path}.pictures"), name, true)).flatten();
            plan_pictures.push(Parcel { is_note: false, items: items.collect() });
            if let Some(run) = &plan.run {
                let about = in_words(store, &plan.project, Place::TestRun(&plan.name));
                words.extend(about);
                let names = store.run_files_to_send(&plan).into_iter();
                let items = names.filter_map(|name| file(&run.folder, &format!("{path}.run"), &name, false)).flatten();
                plan_pictures.push(Parcel { is_note: false, items: items.collect() });
            }
        }
    }
    for project in projects.iter().filter(|project| is_sent(project)) {
        words.extend(pages(store, project));
        words.extend(cases(store, project));
    }
    // Only what they're called and what you said. The films themselves are big, and an AI has made them itself.
    let films = store.films().into_iter().filter(|film| is_sent(&film.project) && film.unreadable.is_empty());
    let films = films.filter_map(|film| {
        let text = serde_json::to_string(&film.film).ok()?;
        Some(Item::words(format!("{}/films/{}/film.json", film.project, film.name), text))
    });
    let films = Parcel { is_note: false, items: films.collect() };
    let notes = store.list().into_iter().filter(|it| is_sent(&it.project) && is_open(it));
    let notes = notes.filter_map(|listed| Some(Parcel { is_note: true, items: note(&listed)? }));
    // An AI hears when you're through with a film, and what your notes say is wrong with it. So those go first.
    let words = Parcel { is_note: false, items: words };
    plan_pictures.into_iter().chain([words]).chain(notes).chain([films]).collect()
}

/// The words of a project's wiki. An AI has made the pictures itself, so those only stay here.
fn pages(store: &Store, project: &str) -> Vec<Item> {
    let its = |name: &str| [Place::AboutPage(name), Place::Page(name)].map(|place| in_words(store, project, place));
    store.pages_of(project).iter().flat_map(|page| its(&page.page.name)).flatten().collect()
}

fn cases(store: &Store, project: &str) -> Vec<Item> {
    let its = |name: &str| [Place::AboutCase(name), Place::Case(name)].map(|place| in_words(store, project, place));
    store.cases_of(project).iter().flat_map(|case| its(&case.name)).flatten().collect()
}

/// None if it was deleted meanwhile.
fn in_words(store: &Store, project: &str, place: Place) -> Option<Item> {
    Some(Item::words(format!("{project}/{}", place.path()), words(&store.place(project, place)).ok()??))
}

/// How much each project would take, whether it's turned on or not.
pub fn amounts(store: &Store) -> BTreeMap<String, Amount> {
    let mut all: BTreeMap<String, Amount> = BTreeMap::new();
    for listed in store.list().iter().filter(|it| is_open(it)) {
        let amount = all.entry(listed.project.clone()).or_default();
        amount.notes += 1;
        amount.size += listed
            .note
            .files_to_send()
            .iter()
            .filter_map(|name| about(&inside(&listed.folder, name)?))
            .map(|it| it.0)
            .sum::<u64>();
    }
    all
}

/// Only what an AI needs of your settings: what you call the projects that are turned on, and that they're there.
fn names(settings: &Settings, projects: &[String]) -> String {
    let apps: Vec<_> = projects.iter().map(|project| json!({ "exe": "", "project": project })).collect();
    let names: BTreeMap<_, _> = settings.names.iter().filter(|(project, _)| projects.contains(project)).collect();
    json!({ "apps": apps, "names": names }).to_string()
}

/// Its size, and when it was changed.
pub(crate) fn about(file: &Path) -> Option<(u64, String)> {
    let about = fs::metadata(file).ok().filter(|about| about.is_file() && about.len() > 0)?;
    let at = about.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis();
    Some((about.len(), format!("{}-{at}", about.len())))
}

/// One of the files in a folder as it's sent, and before it a smaller one if it's a picture that an AI is shown. None if it
/// isn't there. `at` is the path of the folder in the cloud copy.
pub(crate) fn file(folder: &Path, at: &str, name: &str, is_shown: bool) -> Option<Vec<Item>> {
    // The note's file says the names, and anything can write that.
    let file = inside(folder, name)?;
    let (size, stamp) = about(&file)?;
    let path = format!("{at}/{name}");
    let mut items = Vec::new();
    if is_shown && !(size <= SMALL && name.ends_with(".jpg")) {
        let what = What::Smaller(folder.into(), name.into());
        items.push(Item { path: small_name(&path), stamp: stamp.clone(), size: 0, what });
    }
    items.push(Item { path, stamp, size, what: What::File(file) });
    Some(items)
}

/// The same for one of a note's.
pub(crate) fn note_file(listed: &Listed, at: &str, name: &str) -> Option<Vec<Item>> {
    file(&listed.folder, at, name, pictures::names(&listed.note).contains(&name))
}

/// None if it was deleted meanwhile.
fn note(listed: &Listed) -> Option<Vec<Item>> {
    let folder = format!("{}/{}", listed.project, listed.id);
    let words = fs::read_to_string(listed.folder.join("note.json")).ok()?;
    let mut items: Vec<_> =
        listed.note.files_to_send().iter().filter_map(|name| note_file(listed, &folder, name)).flatten().collect();
    items.push(Item::words(format!("{folder}/note.json"), words.trim_start_matches('\u{feff}').into()));
    Some(items)
}
