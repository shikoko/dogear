// What's in the menu: the places that there are, and how many things need you in each.
import type { Listed, Status } from "../api";
import type { Case } from "../caseApi";
import type { Film } from "../filmApi";
import type { Plan } from "../planApi";
import type { Place } from "../usePlaces";
import type { Page } from "../wikiApi";
import { standing } from "./films";
import { canTest } from "./plans";
import { inRounds, isRound } from "./rounds";
import { isNews } from "./wiki";

/** A project's, or everyone's. */
export interface Its {
  notes: Listed[];
  plans: Plan[];
  films: Film[];
  pages: Page[];
  cases: Case[];
  isOne: boolean;
}

/** One with nothing in it isn't there, if only Claude can put something in it. The people are always one project's. */
export function placesOf({ films, pages, cases, isOne }: Its): Place[] {
  return [
    "home",
    "notes",
    "plans",
    ...(films.length > 0 ? ["films" as const] : []),
    ...(pages.length > 0 ? ["wiki" as const] : []),
    ...(cases.length > 0 ? ["cases" as const] : []),
    ...(isOne ? ["people" as const] : []),
    "statistics",
  ];
}

const toCheck = (notes: Listed[]) => notes.filter((it) => it.note.status === "check").length;

/** The plans of a round count once, as they're one row. `all` are everyone's notes, for what you said about a film. */
export const needsOf = ({ notes, plans, films, pages, cases }: Its, all: Listed[]): Partial<Record<Place, number>> => ({
  notes: toCheck(notes),
  plans: inRounds(plans.filter((it) => !it.archived)).filter((it) => (isRound(it) ? it.plans.some(canTest) : canTest(it))).length,
  films: films.filter((it) => ["look", "noted"].includes(standing(it, all))).length,
  wiki: pages.filter((it) => !it.archived && isNews(it)).length,
  cases: cases.filter((it) => !it.archived && it.state === "again").length,
});

const ORDER: Status[] = ["check", "new", "claude", "fixed"];

/** Which notes to list when you come to them: what waits for you, or the ones you looked at last. */
export function firstTab(notes: Listed[], last: Status): Status {
  const has = (status: Status) => notes.some((it) => it.note.status === status);
  return has("check") ? "check" : has(last) ? last : (ORDER.find(has) ?? last);
}
