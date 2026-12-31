// The pages of a project's wiki: what they're grouped by, how one is found, and what links to it.
import type { Listed, Status } from "../api";
import type { Does, Page } from "../wikiApi";
import { blocksOf, plain } from "./links";
import { titleOf } from "./plans";

export const keyOf = ({ project, name }: Pick<Page, "project" | "name">) => `${project}/${name}`;

/** You haven't seen it, or not as it is now. */
export const isNews = (page: Page) => page.isNew || page.news.length > 0;

/** The page's mark, if it has one. */
export const markOf = (page: Page) => (page.isNew ? "New" : page.news.length > 0 ? "Changed" : "");

const NO_KIND = "Everything else";

export interface KindOf {
  name: string;
  pages: Page[];
}

/** The pages by their kinds, which are in the order of the alphabet. "People" and "people" are the same one. */
export function byKind(pages: Page[]): KindOf[] {
  const kinds = new Map<string, KindOf>();
  for (const page of pages) {
    const name = page.kind || NO_KIND;
    const kind = kinds.get(name.toLowerCase()) ?? { name, pages: [] };
    kind.pages.push(page);
    kinds.set(name.toLowerCase(), kind);
  }
  return [...kinds.values()].sort((a, b) => Number(a.name === NO_KIND) - Number(b.name === NO_KIND) || a.name.localeCompare(b.name));
}

/** What's in a text, one piece for each item of a list and each sentence apart, without the marks for links and code. */
const piecesOf = (text: string) =>
  blocksOf(text).flatMap((block) => (block.is === "list" ? block.items.map((it) => it.text) : block.is === "table" ? block.rows.map((row) => row.join(", ")) : [block.text]));

/** Everything that a page says, in pieces. It's read once for each. */
const TEXTS = new WeakMap<Page, string[]>();
export function textOf(page: Page): string[] {
  const known = TEXTS.get(page);
  if (known) return known;
  const under = page.sections.flatMap(({ name, what, text, steps, actions }) => [
    // Every page has the other headings.
    ...(what === "words" ? [name] : []),
    ...piecesOf(text),
    ...steps.flatMap((part) => [part.name, part.about, ...part.steps.flatMap((step) => [titleOf(step), ...step.parts.map((it) => it.text)])]),
    ...actions.map((action) => action.name),
  ]);
  const all = [...piecesOf(page.about), page.where, ...page.pictures.map((it) => it.words), ...under].map((words) => plain(words).replace(/\s+/g, " ").trim()).filter(Boolean);
  TEXTS.set(page, all);
  return all;
}

export interface Found {
  page: Page;
  /** Where the words are in its text, with a little around them. Empty if they're all in its title. */
  around: { before: string; words: string; after: string } | null;
}

/** So many letters show before what was found. */
const BEFORE = 28;

/** The pages with every one of these words, the ones with them in their title first. */
export function find(pages: Page[], said: string): Found[] {
  const words = said.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) return pages.map((page) => ({ page, around: null }));
  const ranked = pages.flatMap((page) => {
    const title = page.title.toLowerCase();
    const text = textOf(page);
    const about = [page.name, page.kind, ...text].join("\n").toLowerCase();
    if (!words.every((word) => title.includes(word) || about.includes(word))) return [];
    const missing = words.find((word) => !title.includes(word)) ?? "";
    const piece = missing && text.find((it) => it.toLowerCase().includes(missing));
    const rank = title.startsWith(words.join(" ")) ? 0 : missing ? 2 : 1;
    return [{ page, rank, around: piece ? aroundOf(piece, missing) : null }];
  });
  return ranked.sort((a, b) => a.rank - b.rank).map(({ page, around }) => ({ page, around }));
}

function aroundOf(text: string, word: string) {
  const at = text.toLowerCase().indexOf(word);
  const start = at <= BEFORE ? 0 : Math.min(text.indexOf(" ", at - BEFORE) + 1, at);
  return { before: `${start > 0 ? "…" : ""}${text.slice(start, at)}`, words: text.slice(at, at + word.length), after: text.slice(at + word.length) };
}

/** The pages of its project that link to it. */
export const linksTo = (page: Page, pages: Page[]) =>
  pages.filter((it) => it.project === page.project && !it.archived && it.name !== page.name && it.links.includes(page.name));

/** Where it is in the app: the first place that one of its buttons goes to, or else one of its steps. */
export function placeOf(page: Page): Does | undefined {
  const does = page.sections.flatMap((section) => section.actions.flatMap((action) => action.does)).find((it) => it.goes);
  const steps = page.sections.flatMap((section) => section.steps.flatMap((part) => part.steps));
  const command = steps.flatMap((step) => step.parts).find((part) => part.what === "there")?.commands[0];
  return does ?? (command === undefined ? undefined : { command, goes: true });
}

export const actionsOf = (page: Page) => page.sections.flatMap((section) => section.actions);

/** The page is about something that's where you are in the app now. */
function isHere(page: Page, area: string): boolean {
  const here = area.trim().toLowerCase();
  return !!here && page.where.toLowerCase().split(",").some((place) => place.trim() === here);
}

/** The pages for the small box, by their kinds, with the ones about where you are first. */
export function nearFirst(pages: Page[], area: string): KindOf[] {
  const [here, others] = [pages.filter((it) => isHere(it, area)), pages.filter((it) => !isHere(it, area))];
  return here.length > 0 ? [{ name: area.trim(), pages: here }, ...byKind(others)] : byKind(others);
}

/** The notes that belong to a page, the newest first. */
export function notesOf(page: Page, notes: Listed[]): Record<"todo" | "check" | "fixed", Listed[]> {
  const its = notes.filter((it) => it.project === page.project && it.note.page === page.name);
  const of = (...all: Status[]) => its.filter((it) => all.includes(it.note.status));
  return { todo: of("new", "claude"), check: of("check"), fixed: of("fixed") };
}
