// What the notebook asks the app about preview films. The shapes match films.rs and film_page.rs.
import { invoke } from "@tauri-apps/api/core";
import type { Mark } from "./lib/marks";

/** A film of something before it's in the app, that Claude sent for you to look at. */
export interface Film {
  project: string;
  name: string;
  folder: string;
  title: string;
  /** The oldest first. The first one is version 1. */
  versions: FilmVersion[];
  unreadable: string;
}

export interface FilmVersion {
  file: string;
  /** When it came. */
  at: string;
  /** What to look for, in Claude's words. */
  look: string;
  /** How long one of its pictures shows, in seconds. 0 if the file doesn't say. */
  frame: number;
  /** When you said that it looks right. */
  rightAt?: string;
  /** When you said that it needs changes. */
  wrongAt?: string;
}

/** What you say about a version once you're through with it. `wrong`: it needs changes. */
export type FilmAnswer = "right" | "wrong";

/** The moment in a film that a note is about. */
export interface FilmMoment {
  name: string;
  title: string;
  version: number;
  seconds: number;
  /** Which picture of the film it is, from 1. 0 if that isn't known. */
  frame: number;
}

type Which = Pick<Film, "project" | "name">;
const which = ({ project, name }: Which) => ({ project, name });

/** Every film, the one that came last first. */
export const films = () => invoke<Film[]>("films");
/** Says that a version looks right or needs changes. `null` takes that back. */
export const answerFilm = (film: Which, version: number, answer: FilmAnswer | null) => invoke<void>("answer_film", { ...which(film), version, answer });
/** The picture that a note is going to be about, as a PNG. The app holds on to it until the note is saved. */
export const keepFrame = (png: Uint8Array) => invoke<void>("keep_film_frame", png);
/** `picture` if the app has the one for this note. */
export const noteOnFilm = (film: Which, moment: Pick<FilmMoment, "version" | "seconds" | "frame">, text: string, marks: Mark[], picture: boolean) =>
  invoke<void>("note_on_film", { ...which(film), moment, text, marks, picture });
export const deleteFilm = (film: Which) => invoke<void>("delete_film", which(film));
export const openFilmFolder = (film: Which) => invoke<void>("open_film_folder", which(film));
