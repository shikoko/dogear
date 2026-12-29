//! The shared projects of this PC, as `cloud.json` keeps them: the ones you share, and the ones somebody shares with you.

use std::path::Path;

use dogear_notes::settings::Settings;
use dogear_notes::store::folder_name;
use serde::{Deserialize, Serialize};

use super::asks::{About, Person};
use super::follow::{Now, OfProject, Shares};
use crate::kept::Kept;

/// The number of whoever shares a project.
const OWNER: u32 = 1;

/// One shared project.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Together {
    /// Its folder here.
    pub here: String,
    /// What its folder is called where it's shared.
    pub there: String,
    /// The address of the cloud copy that it's in. Empty for your own.
    pub at: String,
    /// The app that you chose for it, and the project that app had until then. Empty if it had none.
    pub app: Option<(String, String)>,
    /// Your number there. 0 until it was reached.
    pub me: u32,
    pub people: Vec<Person>,
    /// How it was when it was last reached.
    pub now: OfProject,
}

impl Together {
    /// It's yours, and you share it.
    pub fn is_mine(&self) -> bool {
        self.at.is_empty()
    }

    pub fn shares(&self) -> Shares {
        Shares { here: self.here.clone(), there: self.there.clone() }
    }

    /// What it's like now. True if that's news, and not only when somebody was there last.
    pub fn learn(&mut self, from: &Now, now: OfProject) -> bool {
        let still = |of: &OfProject| {
            let mut of = of.clone();
            of.members.iter_mut().for_each(|member| member.last = 0);
            of
        };
        let is_news = self.me != from.me || self.people != from.people || still(&self.now) != still(&now);
        (self.me, self.people, self.now) = (from.me, from.people.clone(), now);
        is_news
    }
}

impl Kept {
    pub fn together(&self, here: &str) -> Option<&Together> {
        self.shared.iter().find(|it| it.here == here)
    }

    /// The folders of the ones you share.
    pub fn mine(&self) -> Vec<String> {
        self.shared.iter().filter(|it| it.is_mine()).map(|it| it.here.clone()).collect()
    }

    /// You share a project. It's in your cloud copy then, if it wasn't already.
    pub fn share(&mut self, project: &str) {
        if self.together(project).is_none() {
            self.shared.push(Together {
                here: project.into(),
                there: project.into(),
                me: OWNER,
                ..Together::default()
            });
        }
        if !self.projects.iter().any(|it| it == project) {
            self.turn(project, true);
        }
    }

    /// It isn't shared here any more, or you've left it.
    pub fn apart(&mut self, here: &str) -> Option<Together> {
        let at = self.shared.iter().position(|it| it.here == here)?;
        Some(self.shared.remove(at))
    }

    /// Without your own cloud copy. What others share with you isn't in that.
    pub fn without_a_copy(&self) -> Self {
        let shared = self.shared.iter().filter(|it| !it.is_mine()).cloned().collect();
        Self { called: self.called.clone(), shared, ..Self::default() }
    }
}

/// Gives a project that you've joined a folder here, and the app that you chose for it. A project of your own with the same
/// name stays apart from it, as its notes are only yours.
pub fn settle_in(settings: &mut Settings, root: &Path, at: &str, about: &About, exe: Option<&str>) -> Together {
    let app = exe.map(|exe| {
        let before = settings.project(exe).unwrap_or_default().to_string();
        settings.remove(exe);
        (exe.to_lowercase(), before)
    });
    let taken = settings.projects(root);
    let is_free = |name: &str| {
        let same = |other: &str| other.to_lowercase() == name.to_lowercase();
        !taken.iter().any(|it| same(it) || same(settings.name_of(it)))
    };
    let with = format!("{} with {}", about.name, about.by);
    let more = (2..).map(|number| format!("{with} {number}"));
    let mut names = [about.name.clone(), with.clone()].into_iter().chain(more);
    let name = names.find(|name| is_free(name) && is_free(&folder_name(name))).unwrap_or_default();
    let here = folder_name(&name);
    settings.names.remove(&here);
    if here != name {
        settings.names.insert(here.clone(), name);
    }
    if let Some((exe, _)) = &app {
        // The names aren't empty.
        let _ = settings.add(exe, &here);
    }
    Together { here, there: about.project.clone(), at: at.into(), app, ..Together::default() }
}

/// The project isn't on this PC any more. Its app is as it was before you joined.
pub fn settle_out(settings: &mut Settings, left: &Together) {
    let its: Vec<_> = settings.apps.iter().filter(|app| app.project == left.here).map(|app| app.exe.clone()).collect();
    for exe in its {
        settings.remove(&exe);
        if let Some((_, before)) = left.app.as_ref().filter(|(chosen, before)| *chosen == exe && !before.is_empty()) {
            let _ = settings.add(&exe, before);
        }
    }
    settings.names.remove(&left.here);
    settings.folders.remove(&left.here);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn about(name: &str) -> About {
        let (by, project) = ("Bogdan".into(), "UnrealEditor".into());
        About { by, project, name: name.into(), plans: 0, notes: 0, films: 0 }
    }

    #[test]
    fn a_project_you_join_stays_apart_from_your_own() {
        let root = tempfile::tempdir().unwrap();
        let mut settings = Settings::default();
        settings.add("Town.exe", "Lantern Town").unwrap();
        let joined = settle_in(&mut settings, root.path(), "https://a", &about("Lantern Town"), Some("Town.exe"));
        // There was nothing in it yet, so its name is free.
        assert_eq!((joined.here.as_str(), joined.there.as_str()), ("Lantern Town", "UnrealEditor"));
        assert_eq!(settings.project("town.exe"), Some("Lantern Town"));
        settle_out(&mut settings, &joined);
        assert_eq!(settings.project("town.exe"), Some("Lantern Town"), "it's your own again");

        fs::create_dir(root.path().join("lantern town")).unwrap();
        let joined = settle_in(&mut settings, root.path(), "https://a", &about("Lantern Town"), Some("Town.exe"));
        assert_eq!(joined.here, "Lantern Town with Bogdan");
        assert_eq!(settings.project("town.exe"), Some("Lantern Town with Bogdan"));
        fs::create_dir(root.path().join(&joined.here)).unwrap();
        let another = settle_in(&mut settings, root.path(), "https://b", &about("Lantern Town"), None);
        assert_eq!(another.here, "Lantern Town with Bogdan 2");
        settle_out(&mut settings, &joined);
        assert_eq!(settings.project("town.exe"), Some("Lantern Town"));

        // One that Windows can't have as a folder.
        let mut settings = Settings::default();
        let odd = settle_in(&mut settings, root.path(), "https://a", &about("Town: the game"), Some("a.exe"));
        assert_eq!((odd.here.as_str(), settings.name_of(&odd.here)), ("Town the game", "Town: the game"));
        settings.add("b.exe", &odd.here).unwrap();
        settle_out(&mut settings, &odd);
        assert_eq!(settings, Settings::default(), "neither of its apps is recorded");
    }

    #[test]
    fn what_others_share_isnt_in_your_own_cloud_copy() {
        let mut kept = Kept { called: "Ana".into(), ..Kept::default() };
        kept.share("Town");
        kept.share("Town");
        kept.shared.push(Together { here: "Paint".into(), at: "https://b".into(), ..Together::default() });
        assert_eq!((kept.mine(), kept.projects.clone()), (vec!["Town".to_string()], vec!["Town".to_string()]));
        let without = kept.without_a_copy();
        assert_eq!((without.called.as_str(), without.shared.len(), without.projects.len()), ("Ana", 1, 0));
        assert!(kept.apart("Paint").is_some_and(|it| !it.is_mine()) && kept.apart("Paint").is_none());
    }
}
