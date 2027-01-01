import { useState } from "react";
import type { Case } from "./caseApi";
import type { Wanted } from "./lib/arrange";
import { type CaseField, type CaseGroup, fieldsOf, fitting, grouped, keyOf, type Order, sorted, stillThere } from "./lib/cases";
import { keyOf as pageKey } from "./lib/wiki";
import type { Page } from "./wikiApi";

/** Where the browser keeps it, so that the list is the same the next time Dogear opens. */
const KEPT = "cases-by";

/** What's kept while you look at one of them, and go back. */
export interface CaseLook {
  by: string;
  order: Order;
  wanted: Wanted;
  said: string;
  /** The keys of the ones that are ticked. */
  ticked: string[];
}

export function useCaseLook() {
  const [look, setLook] = useState<CaseLook>(() => ({ by: localStorage.getItem(KEPT) ?? "state", order: { by: "title", back: false }, wanted: {}, said: "", ticked: [] }));
  function onLook(next: Partial<CaseLook>) {
    if (next.by) localStorage.setItem(KEPT, next.by);
    setLook((now) => ({ ...now, ...next }));
  }
  return [look, onLook] as const;
}

export interface CaseList {
  /** The ones there are to choose from, without the ones that an AI took out. */
  all: Case[];
  fields: CaseField[];
  by: CaseField;
  wanted: Wanted;
  groups: CaseGroup[];
  /** What's in the groups, each once, from top to bottom. */
  listed: Case[];
  /** What a button that tests them is for: the ticked ones, or else all that are listed. */
  toTest: Case[];
  ticked: Case[];
  /** The ones that an AI took out. */
  out: Case[];
}

/** The test cases as they're listed. */
export function caseList(cases: Case[], pages: Page[], look: CaseLook): CaseList | null {
  const all = cases.filter((it) => !it.archived);
  const fields = fieldsOf(new Map(pages.map((it) => [pageKey(it), it.title])));
  const by = fields.find((it) => it.key === look.by) ?? fields[0];
  if (!by) return null;
  const wanted = stillThere(look.wanted, fields, all);
  const words = look.said.toLowerCase().split(/\s+/).filter(Boolean);
  const found = all.filter((it) => {
    const says = [it.title, it.text, ...fields.flatMap((field) => field.of(it))].join("\n").toLowerCase();
    return words.every((word) => says.includes(word));
  });
  const groups = grouped(sorted(fitting(found, wanted, fields), look.order, fields), by);
  // From top to bottom, as they're tested then, too.
  const listed = [...new Set(groups.flatMap((it) => it.cases))];
  // Also the ones that a filter hides now, so that you can tick some of several kinds.
  const ticked = [...new Set([...listed, ...all])].filter((it) => look.ticked.includes(keyOf(it)));
  const ready = (ticked.length > 0 ? ticked : listed).filter((it) => !it.unreadable);
  return { all, fields, by, wanted, listed, groups, ticked, toTest: ready, out: cases.filter((it) => it.archived) };
}
