import { convertFileSrc } from "@tauri-apps/api/core";
import type { Listed } from "../api";
import type { Film, FilmAnswer, FilmMoment, FilmVersion } from "../filmApi";

export const keyOf = (film: Pick<Film, "project" | "name">) => `${film.project}/${film.name}`;

/** The key of the film that a note is about. */
export const filmOf = ({ project, note }: Listed) => (note.film ? keyOf({ project, name: note.film.name }) : "");

/** Its newest version, and that one's number. */
export const newest = (film: Film): FilmVersion | undefined => film.versions.at(-1);

/** The notes you made on a film, in the order of the film. */
export const notesOn = (film: Film, notes: Listed[]): Listed[] =>
  notes
    .filter((it) => it.project === film.project && it.note.film?.name === film.name)
    .sort((a, b) => (a.note.film?.seconds ?? 0) - (b.note.film?.seconds ?? 0));

/** What you said about a version, if you're through with it. Two people can each say something else, and then it needs changes. */
export const answerTo = ({ rightAt, wrongAt }: FilmVersion): FilmAnswer | null => (wrongAt ? "wrong" : rightAt ? "right" : null);

/** `look`: you haven't said anything about its newest version. `noted`: you made notes on it, and aren't through with it. */
export type Standing = "look" | "noted" | FilmAnswer;

export function standing(film: Film, notes: Listed[]): Standing {
  const version = newest(film);
  const answer = version && answerTo(version);
  return answer || (notesOn(film, notes).some((it) => it.note.film?.version === film.versions.length) ? "noted" : "look");
}

/** The next film to look at after this one, if there is one. One that you made notes on comes after the new ones. */
export function nextToSee(film: Film | undefined, films: Film[], notes: Listed[]): Film | undefined {
  const that = (stands: Standing) => films.find((it) => it !== film && !it.unreadable && standing(it, notes) === stands);
  return that("look") ?? that("noted");
}

/** The web page's address for a version's file. */
export function filmAddress({ folder }: Film, { file }: FilmVersion): string {
  return convertFileSrc([folder, file].join(folder.includes("\\") ? "\\" : "/"));
}

/** For a film whose file doesn't say how fast it goes, until it has played. */
const USUAL = 1 / 30;
/** A time that's written down is rounded a little, up or down. */
const ROUNDED = 0.1;

/** Which picture of the film is showing at this time, from 0. */
export const pictureAt = (seconds: number, frame: number) => Math.max(0, Math.floor(seconds / (frame || USUAL) + ROUNDED));

/** Where to go for that picture: its middle, as its edges are rounded. */
export const middleOf = (picture: number, frame: number) => (picture + 0.5) * (frame || USUAL);

/** The usual speeds of films, in pictures a second. The likely one comes first where two are nearly the same. */
const RATES = [10, 12, 15, 24, 25, 30, 48, 50, 60, 90, 120, 24000 / 1001, 30000 / 1001, 60000 / 1001];

/** How long each picture shows, from the shortest time there was between two. That's rounded to thousandths in some files. */
export function frameFrom(shortest: number): number {
  const within = (most: number) => RATES.map((rate) => 1 / rate).find((it) => Math.abs(it - shortest) <= most);
  return within(0.00001) ?? within(0.0011) ?? shortest;
}

/** "2.04 s", or "1:12.04" for a long one. */
export function clock(seconds: number): string {
  const [minutes, rest] = [Math.floor(seconds / 60), seconds % 60];
  return minutes > 0 ? `${minutes}:${rest.toFixed(2).padStart(5, "0")}` : `${rest.toFixed(2)} s`;
}

/** "The dog jumps, version 2, at 2.04 s" */
export const momentOf = ({ title, version, seconds }: FilmMoment) => `${title}, version ${version}, at ${clock(seconds)}`;
