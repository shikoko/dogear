//! The tools for preview films: an AI sends them, and reads what the person says about them.

use std::fmt::Write;

use chrono::Local;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::service::RequestContext;
use rmcp::{RoleServer, tool, tool_router};

use super::inputs::{FilmToSend, ReadFilms, SendFilms};
use super::pages::{note_in_a_line, start};
use super::ready::list;
use super::testing::known;
use super::{Server, film_news, in_words};
use crate::done::Done;
use crate::error::{Error, Result as Went};
use crate::films::{ListedFilm, NewFilm};
use crate::store::Listed;
use crate::who::Who;

#[tool_router(router = film_tools, vis = "pub(super)")]
impl Server {
    /// Shows the person films of something before it's in the app, like a new animation, in Dogear. It doesn't need a note or
    /// a plan. They play it, go through it one frame at a time, slow it down, and make notes on a moment of it, or say that
    /// it looks right.
    ///
    /// Look at the film yourself first. Give it a title that says what happens in it, and say in a sentence what to look for.
    /// To show it again after a change, send it with the same title, or with its name in `film`. That's a newer version: the
    /// older one and its notes stay, and the person can play both side by side. So keep the same length, side and size.
    ///
    /// Then call `wait_for_person` with the names in `films`, and with `notes` to hear of their notes too. `read_films` says
    /// what they think of each version. Each film is saved by itself: a mistake in one doesn't hold up the others.
    #[tool(annotations(
        title = "Send films to look at",
        read_only_hint = false,
        destructive_hint = false,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    fn send_films(
        &self,
        Parameters(asked): Parameters<SendFilms>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(self.show(asked))
    }

    /// Reads what the person said in Dogear about the films you sent with `send_films`: which versions look right, and the
    /// notes they made on each, with the time and the frame. `read_note` gives all of a note, with the picture of that
    /// frame and what they drew on it.
    #[tool(annotations(title = "Read what they think of films", read_only_hint = true, open_world_hint = false))]
    fn read_films(
        &self,
        Parameters(asked): Parameters<ReadFilms>,
        from: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        self.was_asked(&from);
        in_words(self.about_films(&asked))
    }
}

impl Server {
    fn show(&self, asked: SendFilms) -> Went<String> {
        let project = known(&self.store, &asked.project)?;
        let count = asked.films.len();
        let (mut sent, mut wrong) = (Vec::new(), Vec::new());
        for film in asked.films {
            let title = film.title.clone();
            match self.show_one(&project, film) {
                Ok(words) => sent.push(words),
                Err(problem) => wrong.push((title, problem)),
            }
        }
        match (wrong.len(), sent.is_empty()) {
            (0, true) => return Err(Error::said("There are no films in `films`.")),
            (1, true) => return Err(wrong.remove(0).1),
            (_, true) => return Err(Error::said(format!("None of the {count} films is saved.{}", list(&wrong)))),
            _ => {}
        }
        let mut words = String::new();
        if !wrong.is_empty() {
            let _ = write!(
                words,
                "{} of the {count} films aren't saved. Put them right, and send only them again.{}\n\n",
                wrong.len(),
                list(&wrong)
            );
        }
        let _ = write!(
            words,
            "In Dogear, under Films:\n{}\n\nTell the person that they're there. Then call `wait_for_person` with their names in \
             `films`, and with `notes`: it ends when they say that one looks right, or make a note on one.",
            sent.concat()
        );
        Ok(words)
    }

    fn show_one(&self, project: &str, asked: FilmToSend) -> Went<String> {
        let at = Local::now();
        let video = asked.video.trim().trim_matches(['`', '"']).to_string();
        let new = NewFilm { film: asked.film, title: asked.title, look: asked.look, video };
        let here = NewFilm { video: self.after(&new.video)?, ..new.clone() };
        let sent = self.store.add_film(project, here, at).map_err(|problem| self.by_name(problem))?;
        let (name, version) = (sent.film.name.clone(), sent.film.version());
        // The same name on the person's computer, whatever other films there are.
        self.did(|| Done::Film { project: project.into(), name: name.clone(), film: new, at });
        Ok(if sent.same {
            format!("\n- `{name}`: still version {version}, as it's the same film. What to look for is changed.")
        } else if version > 1 {
            format!("\n- `{name}`: version {version}. The person can compare it with the older ones.")
        } else {
            format!("\n- `{name}`")
        })
    }

    fn about_films(&self, asked: &ReadFilms) -> Went<String> {
        let project = known(&self.store, &asked.project)?;
        let named = asked.film.trim().trim_matches(['`', '"']);
        let mut films: Vec<_> = self.store.films().into_iter().filter(|it| it.project == project).collect();
        if films.is_empty() {
            return Ok(format!("There are no films for {project} yet. `send_films` shows the person one."));
        }
        if !named.is_empty() {
            let names: Vec<_> = films.iter().map(|it| format!("`{}`", it.name)).collect();
            films.retain(|it| it.name.eq_ignore_ascii_case(named));
            if films.is_empty() {
                return Err(Error::said(format!("There's no film \"{named}\". There are {}.", names.join(", "))));
            }
        }
        let notes = self.store.list();
        let who = self.store.who(&project);
        let words: Vec<_> = films.iter().map(|film| about(film, &notes, &who)).collect();
        // It gets the films whether this works or not.
        let _ = film_news::have_been_read(&self.store, &project, &films);
        Ok(words.join("\n\n"))
    }
}

/// All there is about one film, its newest version first.
fn about(film: &ListedFilm, notes: &[Listed], who: &Who) -> String {
    let mut words = format!("`{}`: \"{}\"", film.name, film.film.title);
    if !film.unreadable.is_empty() {
        return format!("`{}` can't be read ({}).", film.name, film.unreadable);
    }
    for (at, version) in film.film.versions.iter().enumerate().rev() {
        let number = at + 1;
        let on_it = |it: &&Listed| {
            let its = it.note.film.as_ref();
            it.project == film.project && its.is_some_and(|its| its.name == film.name && its.version == number)
        };
        let mut its: Vec<_> = notes.iter().filter(on_it).collect();
        let seconds = |it: &Listed| it.note.film.as_ref().map_or(0.0, |its| its.seconds);
        its.sort_by(|one, other| seconds(one).total_cmp(&seconds(other)));
        let said = match (version.right_at.as_str(), its.len()) {
            ("", 0) => "The person hasn't said anything about it.".into(),
            ("", 1) => "They made a note on it.".into(),
            ("", count) => format!("They made {count} notes on it."),
            (at, _) => format!("**The person says that it looks right**, at {at}."),
        };
        let _ =
            write!(words, "\n\nVersion {number}, sent at {}. {said}\nYou asked: {}", version.at, start(&version.look));
        for it in its {
            let when = it.note.film.as_ref().map(|its| its.when()).unwrap_or_default();
            let _ = write!(words, "\n- At {when}, {}", note_in_a_line(it, who));
        }
    }
    words
}
