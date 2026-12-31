// What the tests of the wiki begin with.
import type { NoteView } from "./api";
import type { Action, Page, PageSection } from "./wikiApi";

/** What the small box has of a wiki, in a project without one. */
export const NO_WIKI: Pick<NoteView, "wiki" | "page" | "pageTitle" | "pagesOf" | "choosing" | "area" | "wikiShortcut"> = {
  wiki: null,
  page: "",
  pageTitle: "",
  pagesOf: "",
  choosing: false,
  area: "",
  wikiShortcut: "",
};

export const section = (name: string, rest: Partial<PageSection>): PageSection => ({ name, what: "words", text: "", steps: [], actions: [], ...rest });

/** A button: what it's called, its commands, and what it asks first. One that begins with "go" goes somewhere. */
export const action = (name: string, commands: string[], sure = ""): Action => ({ name, sure, does: commands.map((command) => ({ command, goes: command.startsWith("go ") })) });

/** A page of Lantern's wiki. */
export const page = (name: string, rest: Partial<Page> = {}): Page => ({
  project: "Lantern",
  name,
  title: name,
  kind: "Things to build",
  version: "",
  where: "",
  changed: "",
  pictures: [],
  picturesIn: "",
  about: "",
  sections: [],
  links: [],
  at: "2026-12-30T10:00:00+00:00",
  isNew: false,
  news: [],
  archived: false,
  deadEnd: false,
  unreadable: "",
  ...rest,
});
