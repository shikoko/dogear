// What the windows ask the app about a project's wiki. The shapes match wiki.rs, wiki_form.rs, wiki_actions.rs and wiki_page.rs.
import { invoke } from "@tauri-apps/api/core";
import type { Plan, Section } from "./planApi";

/** One thing that a button asks the app for. */
export interface Does {
  command: string;
  /** It takes you somewhere, so its command is never shown. */
  goes: boolean;
}

/** A button under "Quick actions". */
export interface Action {
  name: string;
  /** What to ask you first. Empty if it just does it. */
  sure: string;
  does: Does[];
}

export interface PageSection {
  name: string;
  /** What it's for, by its heading: "How it goes", "Quick actions", "Leads to", or anything else. */
  what: "words" | "steps" | "actions" | "leads";
  /** What's under the heading, as it was written. Empty for steps and buttons. */
  text: string;
  /** The steps, in the parts that smaller headings make of them. */
  steps: Section[];
  actions: Action[];
}

/** Something that changed in what a page is about. */
export interface Change {
  words: string;
  at: string;
}

/** A page about how something in the app works. */
export interface Page {
  project: string;
  /** What links go by. It never changes. */
  name: string;
  title: string;
  /** What it's grouped by, in the project's own words. */
  kind: string;
  /** The version that it's about. */
  version: string;
  /** Where that is in the app, with commas between several places. */
  where: string;
  /** What changed last. */
  changed: string;
  /** The files are in `picturesIn`. */
  pictures: { file: string; words: string }[];
  picturesIn: string;
  /** What's over the first heading. */
  about: string;
  sections: PageSection[];
  /** The names of the pages it links to. */
  links: string[];
  /** When it came last. */
  at: string;
  /** You haven't opened it yet. */
  isNew: boolean;
  /** What changed since you opened it last, the oldest first. */
  news: Change[];
  /** An AI took it out of the wiki. */
  archived: boolean;
  /** Nothing says what it leads to. */
  deadEnd: boolean;
  unreadable: string;
}

type Which = Pick<Page, "project" | "name">;
const which = ({ project, name }: Which) => ({ project, name });

/** Every page of every project, by their titles. */
export const pages = () => invoke<Page[]>("pages");
/** You opened it, so it's neither new nor changed any more. */
export const openPage = (page: Which) => invoke<void>("open_page", which(page));
/** Takes the page out of the archive. */
export const putPageBack = (page: Which) => invoke<void>("put_page_back", which(page));
/** A note about the page, typed in the notebook. */
export const noteOnPage = (page: Which, text: string) => invoke<void>("note_on_page", { ...which(page), text });
/** A test plan of its steps, for the version that's running. If there's one already, it's that. */
export const testPage = (page: Which) => invoke<Plan>("test_page", which(page));
export const deletePage = (page: Which) => invoke<void>("delete_page", which(page));

/** Another page is open in the small box. Without a name it's the list. */
export const turnPage = (project: string, name: string) => invoke<void>("turn_page", { project, name });
/** The notebook shows this page, so a note you make now belongs to it. Null if it shows something else. */
export const pageInNotebook = (page: Which | null) => invoke<void>("page_in_notebook", page ? which(page) : { project: "", name: "" });
/** You begin to choose the page of the note you're writing, or you stop that. */
export const choosePage = (choosing: boolean) => invoke<void>("choose_page", { choosing });
/** The note you're writing belongs to this page. Without a name it belongs to none. */
export const noteIsAbout = (name: string) => invoke<void>("note_is_about", { name });
/** The same, for a note you've saved. */
export const putOnPage = (note: { project: string; id: string }, name: string) => invoke<void>("put_on_page", { project: note.project, id: note.id, name });
