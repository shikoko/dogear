//! What each tool takes. The words here are what an AI reads about it, so they say all it needs.

use rmcp::schemars;
use serde::Deserialize;

use crate::labels::KINDS;
use crate::note::Status;
use crate::plan_change::Change;

/// Which notes to show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars", inline)]
pub enum Show {
    #[default]
    ToDo,
    ToCheck,
    Fixed,
    All,
}

impl Show {
    pub fn has(self, status: Status) -> bool {
        match self {
            Self::ToDo => matches!(status, Status::New | Status::Claude),
            Self::ToCheck => status == Status::Check,
            Self::Fixed => status == Status::Fixed,
            Self::All => true,
        }
    }
}

/// What kind of thing a note is about (labels.rs).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars", inline)]
pub enum Kind {
    Look,
    Movement,
    Behaviour,
    Speed,
    Crash,
    Sound,
    Text,
    Idea,
}

impl Kind {
    /// As it's kept in the note.
    pub fn name(self) -> &'static str {
        KINDS[self as usize]
    }
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
#[serde(default)]
#[schemars(crate = "rmcp::schemars")]
pub struct ListNotes {
    /// Only this project's notes, by its name in Dogear. Leave it out for every project.
    pub project: Option<String>,
    /// `to_do`, unless you ask for others: new ones, ones you have, and ones that came back as still
    /// wrong. `to_check`: waiting for the person to check your fix, which is how to find the ones that were
    /// marked with an old branch or version.
    pub show: Show,
    /// Only notes of this kind.
    pub kind: Option<Kind>,
    /// Only notes about this part of the app, as the notes have it.
    pub part: Option<String>,
    /// Only notes that belong to this page of the project's wiki, by its name as `list_pages` gives it.
    pub page: Option<String>,
    /// How many to pass over, to see older ones.
    pub skip: usize,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct ReadNote {
    /// The note's name as `list_notes` gives it, or the path of its folder or its `note.md`.
    pub note: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct LabelNotes {
    /// All the notes to label, once each.
    pub notes: Vec<Label>,
    /// Parts to add to the project's own, only for what none of them covers.
    #[serde(default)]
    pub new_parts: Vec<String>,
}

/// One note, and what it's about.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars", inline)]
pub struct Label {
    /// The note's name as `list_notes` gives it, or the path of its folder or its `note.md`.
    pub note: String,
    pub kind: Kind,
    /// Which part of the app it's about, by its name in the project.
    pub part: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct SeePictures {
    /// The note's name as `list_notes` gives it, or the path of its folder or its `note.md`. For the pictures of a test
    /// plan, the path of one as `read_results` gives it.
    pub note: String,
    /// Up to 8 of the picture names that `read_note` gives. Leave it out for the note's main picture. For a test plan, up to
    /// 8 names or paths of its pictures. Leave it out for the one in `note`.
    #[serde(default)]
    pub pictures: Vec<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct GetFiles {
    /// The note's name as `list_notes` gives it, or the path that `read_results` gives of a note or a picture, or `read_run`
    /// of a film or a log.
    pub note: String,
    /// The names of the files, as `read_note`, `read_results` or `read_run` gives them. Leave it out for all of a note's, or
    /// for the file in `note`.
    #[serde(default)]
    pub files: Vec<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct SendFiles {
    /// Every picture and video you want to send, once each.
    pub files: Vec<FileToSend>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars", inline)]
pub struct FileToSend {
    /// Its name, with the ending: `.png`, `.jpg`, `.webp`, `.mp4` or `.webm`.
    pub name: String,
    /// Its exact size in bytes, as `wc -c` says it. 50 MB at most.
    pub size: u64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct SendPlan {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// The whole plan, in Markdown, as this tool's description says. The title is only what they test in it, like `# The sea
    /// at night`.
    ///
    /// Several small plans are easier than a long one: one for each thing to test. Then they're a round. Give each of
    /// them two more lines under `Branch:`, `Round: The big build` with the same name in all, and `Order: 3` for its
    /// place. The person sees them as one group in that order, with how far they are in each plan and in the round. So
    /// never put a number or "part 2 of 5" in a title. They can have the same branch. To send one again, keep its
    /// `Round:` and its title. When all of them get a new version, can't be tested for a while or can again, one call
    /// of `change_round` says so in every plan. To split a plan that they've started, use `change_plan` with `move`,
    /// and nothing they did is lost.
    ///
    /// Never write "only if the build fails" or "if it isn't 12, tell me" in a step's words, because they'd have to tick it
    /// either way. End the step before it with `Ask:` and a question that Yes or No answers, like `Ask: Did it get to the
    /// end?`. Then start each step that depends on it with `If yes:` or `If no:`, like `- If no: Stop: Tell me what it says`.
    /// They belong to the last step before them that asks, in the same section, and only the ones for the person's answer
    /// are theirs to do.
    ///
    /// A step that checks several notes is one step for the person. They see all of those notes in it, and one answer says
    /// that they're fixed. They can also say that only one of them is still wrong, so `read_results` has a line for each
    /// note. So when one place shows several fixes, put those notes in one step instead of writing it again for each.
    ///
    /// If the project has a wiki (`list_pages`), say which page the plan is about on a line under its title, like `Page:
    /// windmill`. A step about another page ends with `[page: old-mill]`. The notes they make there belong to that page, and
    /// it shows how the plan went.
    ///
    /// Whenever they have to commit something, give that a step with `Commit:` and the branch's name under it. `Files:` can
    /// say what goes in, in a few words, and `Message:` the commit's message.
    ///
    /// If something has to be true before a `Run:` starts, never only say it in words. Write it on a `Needs:` line above that
    /// `Run:`, one thing on each line. Dogear looks when they press Run, and if it isn't so, it tells them and doesn't start
    /// the command. It can look at three things: `Needs: closed Unreal (UnrealEditor.exe)` with the program's own file name,
    /// `Needs: branch feature/rain`, and `Needs: commit 3f9c2b7` for exactly that commit. It counts for every `Run:` under it
    /// in the step, and not for the ones above it. So a commit that they get with `git pull` goes under that. They close
    /// programs and change branches themselves.
    ///
    /// They never have to type or see where a command goes. Write each place on a `There:` line of its own, under the step or
    /// under the `Do:` that it's for, in the order they go: ``There: `go 120 40 8` ``, or ``There: `go baker` `` if the app
    /// knows names. Take coordinates as the app gives them in `goThere`, which is in a note's `place`. Each gets the button Go
    /// there, and a step can have several. A step with a `[note: …]` goes to where they made that note, and needs none.
    ///
    /// Every command and place has its button and its key right beside the words. So say only what to do, like `Do: Go to the
    /// baker`, and never how to do it in Dogear: no "press T", "(Go there)", "press Run" or "copy this". A step can have at most
    /// 40 commands.
    ///
    /// These lines each do something with one command of the app's own console. They go between the other lines, in the order it
    /// happens, and work in test cases too:
    ///
    /// - ``Check: `bag count bread`: 3`` is right if the app answers exactly that. It can also be `at least 3`, `at most 5`, or
    ///   `one of rain, snow`. Use those for what isn't the same each time.
    /// - ``Write down: `time now` `` keeps what the app answers, and never calls it right or wrong. `read_results` and `read_run`
    ///   have it. Use it for what you want to know but can't say before.
    /// - ``Wait until: `door is open bakery`, 2 min`` goes on once the app answers yes. The command only asks, and has to answer
    ///   yes or no. Always say how long it can take, 10 minutes at most. Use it instead of `Wait:` wherever the app can tell.
    /// - ``Repeat: `bell ring`, 5 times`` runs the same command that many times, from 2 to 50. It stops at the first that the app
    ///   refuses.
    /// - `Sure: This starts the baker's quest over. Is that fine?` is for a step whose commands undo something of theirs, like
    ///   a quest's progress. Before a run without them starts, Dogear asks it once for all the steps that have it, and the app
    ///   then doesn't ask again. Write the same words in each of those steps. It's a yes or no question, one for each step.
    ///   A command with the word `reset` in it, like `mill reset`, is asked about without it too, and also when they press it.
    /// - Never write `story keep` or `story back`. Dogear gives them by itself, before and after a run without them, so that
    ///   their story in the app stays as it is.
    ///
    /// If they can't test it yet, never write a first step that says to wait. Say why on a line under the title, like
    /// `Not ready: a fix is being merged`. They see that instead of the steps, until `change_plan` says `ready` or you send
    /// the plan without that line.
    pub plan: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct ReadResults {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// The plan's name, as `send_plan` gives it. Leave it out for the newest. If that's in a round, you get the plan of the
    /// round that the person did something in last.
    #[serde(default)]
    pub plan: String,
    /// Gives the ids of the plan's steps instead of its whole text. That's enough for `change_plan`.
    #[serde(default)]
    pub without_text: bool,
    /// Gives an earlier time they tested this plan instead, before it got a new version or their steps changed: what they
    /// ticked, answered and noted then. It's the number of one that the results list at their end.
    #[serde(default)]
    pub earlier: Option<u32>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct ReadRun {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// The name of the test plan that was run. Leave it out for the last run there was in the project.
    #[serde(default)]
    pub plan: String,
    /// The number of one of its steps, as this gives it without `step`.
    #[serde(default)]
    pub step: Option<usize>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct ReadPc {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct WaitForPerson {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// The names of the plans you sent, as `send_plan` gives them. If a round of testing has several parts, give them all.
    /// Leave it out for the newest.
    #[serde(default)]
    pub plans: Vec<String>,
    /// Also ends when they make a note in this project, about any plan or none, or say that a fix of yours is still wrong.
    /// You don't need a plan for that.
    #[serde(default)]
    pub notes: bool,
    /// The names of films you sent, as `send_films` gives them. Also ends when they say that one of them looks right or needs
    /// changes, and gives their notes on it. You don't need a plan for that. To hear of each note before that, give `notes` too.
    #[serde(default)]
    pub films: Vec<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct SendFilms {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// The films to look at, once each.
    pub films: Vec<FilmToSend>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars", inline)]
pub struct FilmToSend {
    /// What happens in it, in a few words the person would use, like "The dog jumps off a wall". No version number.
    pub title: String,
    /// What to look for in it, in a sentence. For a newer version, also what's different.
    pub look: String,
    /// The full path of the film: H.264 in yuv420p as MP4, or VP9 as WebM. Dogear copies it. Every frame shows for the same
    /// time, 24 to 60 a second, so that the frames the person names are yours. Put nothing on it, like a frame number.
    pub video: String,
    /// The name of the film this is a newer version of, if it has another title now.
    #[serde(default)]
    pub film: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct ReadFilms {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// Only this film, by the name that `send_films` gave. Leave it out for all of them.
    #[serde(default)]
    pub film: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct ChangePlan {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// The plan's name, as `send_plan` gives it.
    pub plan: String,
    /// All the changes, in the order to make them.
    pub changes: Vec<Change>,
}

// A misspelled `except` would change the plans it names, so nothing unknown is taken.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ChangeRound {
    /// The project's name in Dogear, as `list_notes` gives it before the note's own name.
    pub project: String,
    /// The round's name, as its plans have it after `Round:`.
    pub round: String,
    /// The names of the plans to leave as they are, as `send_plan` gives them, like the plan that only builds the app.
    #[serde(default)]
    pub except: Vec<String>,
    /// The app's new version, for each plan's `Version:` line.
    #[serde(default)]
    pub version: String,
    /// Marks the plans as not ready, and says why in a few words that the person understands, like "a fix is being merged".
    /// They see that instead of the steps.
    #[serde(default)]
    pub not_ready: String,
    /// True once they can test the plans: they see the steps again.
    #[serde(default)]
    pub ready: bool,
    /// The round's new name.
    #[serde(default)]
    pub new_name: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct ReadyToCheck {
    /// Every note that's fixed, once each. Give all you have in one call, unless they're on another branch.
    pub notes: Vec<FixedNote>,
    /// The git branch the fixes are on, if there is one.
    #[serde(default)]
    pub branch: String,
    /// What the person has to do before the fixes show, in order, in a few words each, like "Pull",
    /// "Build", "Restart the game". Write the same step the same way every time, as fixes on the same
    /// branch are checked together. Leave it out if there's nothing to do.
    #[serde(default)]
    pub steps: Vec<String>,
    /// The app's first version that has the fixes, written the way the app writes it, so that the person
    /// knows when to look. Only if the app has version numbers, and you know it.
    #[serde(default)]
    pub version: String,
}

/// One note, and what was done about it.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars", inline)]
pub struct FixedNote {
    /// The note's name as `list_notes` gives it, or the path of its folder or its `note.md`.
    pub note: String,
    /// What changed, in a sentence or two of plain words, for the person who wrote the note.
    pub fix: String,
    /// The full path of a video of the fix: H.264 in yuv420p as MP4, or VP9 as WebM. Dogear copies it.
    /// Needed if the note has a video, unless `why_no_after` says why there isn't one.
    #[serde(default)]
    pub after_video: String,
    /// The full path of a picture of the fix: PNG, JPEG or WebP. Dogear copies it.
    #[serde(default)]
    pub after_picture: String,
    /// The picture or video shows the fix in a preview, not in the running app. Dogear labels it as one.
    #[serde(default)]
    pub is_preview: bool,
    /// Why there's no video or picture of the fix, in one short sentence.
    #[serde(default)]
    pub why_no_after: String,
}
