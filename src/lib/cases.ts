// The test cases: where each stands, and how they're filtered, grouped and sorted.
import type { Case, CaseState } from "../caseApi";
import type { Page } from "../wikiApi";
import type { Wanted } from "./arrange";
import { plain } from "./labels";
import { isOlder } from "./version";

export const keyOf = ({ project, name }: Pick<Case, "project" | "name">) => `${project}/${name}`;

/** What needs you comes first. */
export const STATES: { state: CaseState; name: string }[] = [
  { state: "again", name: "Test again" },
  { state: "failed", name: "Failed" },
  { state: "never", name: "Never tested" },
  { state: "passed", name: "Passed" },
];
export const stateName = (state: CaseState) => STATES.find((it) => it.state === state)?.name ?? "";

/** Something to tell test cases apart by. */
export interface CaseField {
  key: string;
  name: string;
  /** None if it doesn't have it, and several for the pages. */
  of: (it: Case) => string[];
  /** What the ones without it are called. */
  without: string;
}

const one = (words: string) => (words ? [words] : []);

/** `titles` has the titles of the wiki's pages by their keys. */
export const fieldsOf = (titles: Map<string, string>): CaseField[] => [
  { key: "state", name: "State", of: (it) => [stateName(it.state)], without: "" },
  { key: "type", name: "Type", of: (it) => one(it.type), without: "No type yet" },
  { key: "part", name: "Part", of: (it) => one(it.part), without: "No part yet" },
  { key: "about", name: "Person or place", of: (it) => one(it.about), without: "No person or place" },
  { key: "page", name: "Wiki page", of: (it) => it.pages.map((page) => titles.get(`${it.project}/${page}`) ?? page), without: "No page" },
  { key: "version", name: "Last worked in", of: (it) => one(it.worked?.version ?? ""), without: "Never worked" },
];

export interface CaseGroup {
  /** What tells it apart. Empty for the ones that don't have it. */
  key: string;
  name: string;
  cases: Case[];
  state?: CaseState | undefined;
}

const hasOne = (it: Case, field: CaseField, any: string[]) => {
  const its = field.of(it).map(plain);
  return its.length === 0 ? any.includes("") : its.some((value) => any.includes(value));
};

/** The ones with everything you look for. `but` is a field that doesn't count. */
export const fitting = (cases: Case[], wanted: Wanted, fields: CaseField[], but?: CaseField) =>
  cases.filter((it) => fields.every((field) => field === but || !wanted[field.key]?.length || hasOne(it, field, wanted[field.key] ?? [])));

/** Without what none of them has any more, or it would hide them all and nothing would show why. */
export function stillThere(wanted: Wanted, fields: CaseField[], cases: Case[]): Wanted {
  const left: Wanted = {};
  for (const field of fields) {
    const values = (wanted[field.key] ?? []).filter((value) => cases.some((it) => hasOne(it, field, [value])));
    if (values.length > 0) left[field.key] = values;
  }
  return left;
}

/** The newest version first. What isn't numbers with dots goes by the alphabet. */
function byVersion(a: string, b: string): number {
  const older = isOlder(a, b);
  return older === undefined ? b.localeCompare(a) : older ? 1 : isOlder(b, a) ? -1 : 0;
}

const stateAt = (name: string) => STATES.findIndex((it) => it.name === name);

/** Two values of a field, in their order. */
function compare(field: CaseField, a: string, b: string): number {
  if (!a || !b) return Number(!a) - Number(!b);
  if (field.key === "state") return stateAt(a) - stateAt(b);
  return field.key === "version" ? byVersion(a, b) : a.localeCompare(b);
}

/** In groups by a field. One that's on several pages is in the group of each. */
export function grouped(cases: Case[], field: CaseField): CaseGroup[] {
  const groups = new Map<string, CaseGroup>();
  for (const it of cases) {
    for (const words of field.of(it).length > 0 ? field.of(it) : [""]) {
      const group = groups.get(plain(words)) ?? {
        key: plain(words),
        name: words || field.without,
        cases: [],
        ...(field.key === "state" && { state: it.state }),
      };
      if (!group.cases.includes(it)) group.cases.push(it);
      groups.set(group.key, group);
    }
  }
  return [...groups.values()].sort((a, b) => compare(field, a.key && a.name, b.key && b.name));
}

/** The pages that no test case belongs to, in the projects that have any. */
export const bareOf = (pages: Page[], cases: Case[]): Page[] =>
  pages.filter((it) => !it.archived && cases.some((one) => one.project === it.project && !one.archived) && casesOf(it, cases).length === 0);

/** How a list is ordered: by a field's key, or "title". */
export interface Order {
  by: string;
  /** The other way round. */
  back: boolean;
}

export function sorted(cases: Case[], { by, back }: Order, fields: CaseField[]): Case[] {
  const field = fields.find((it) => it.key === by);
  const title = (a: Case, b: Case) => a.title.localeCompare(b.title);
  if (!field) return [...cases].sort((a, b) => (back ? title(b, a) : title(a, b)));
  const of = (it: Case) => field.of(it)[0] ?? "";
  const ordered = [...cases].sort((a, b) => {
    const [one, other] = [of(a), of(b)];
    // The ones without it stay at the end, whichever way it goes.
    const way = compare(field, one, other) * (back && one && other ? -1 : 1);
    return way || title(a, b);
  });
  return ordered;
}

/** The ones that belong to a page of the wiki, what needs you first. */
export const casesOf = ({ project, name }: Pick<Page, "project" | "name">, cases: Case[]) =>
  cases
    .filter((it) => it.project === project && !it.archived && it.pages.includes(name))
    .sort((a, b) => STATES.findIndex((it) => it.state === a.state) - STATES.findIndex((it) => it.state === b.state));

/** "Last worked in 0.4.9", or that it never did. */
export const lastWorked = ({ worked, state }: Case) =>
  worked ? `Last worked in ${worked.version || "a version that isn't known"}` : state === "never" ? "Never tested" : "Never worked yet";
