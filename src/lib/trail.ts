// The way to what's open: what each step of it is called, and whether it's still there.
import type { Listed } from "../api";
import type { Case } from "../caseApi";
import type { Film } from "../filmApi";
import type { Plan } from "../planApi";
import type { Spot } from "../usePlaces";
import type { Page } from "../wikiApi";
import { keyOf as caseKey } from "./cases";
import { keyOf as filmKey } from "./films";
import { keyOf as noteKey } from "./notes";
import { keyOf as planKey, nameOf } from "./plans";
import { inRounds, isRound, type Round } from "./rounds";
import { keyOf as pageKey } from "./wiki";

/** Everyone's. */
export interface Everything {
  notes: Listed[];
  plans: Plan[];
  films: Film[];
  pages: Page[];
  cases: Case[];
  /** A round of checking has answers, so it has an end to go to. */
  checked: boolean;
}

/** A round of plans, by its key. */
export const roundAt = (key: string, plans: Plan[]): Round | undefined =>
  inRounds(plans.filter((it) => !it.archived)).find((it): it is Round => isRound(it) && it.key === key);

/** What something that's open is called. Nothing if it isn't there any more. */
export function calledNow(spot: Spot, { notes, plans, films, pages, cases, checked }: Everything): string | undefined {
  switch (spot.is) {
    case "note": {
      // The next one in a round of checking is there for one that's gone.
      if (spot.among === "check" && (checked || notes.some((it) => it.note.status === "check"))) {
        return notes.find((it) => noteKey(it) === spot.key)?.note.text ?? "Check this";
      }
      const listed = notes.find((it) => noteKey(it) === spot.key);
      return listed && (listed.note.text || "The note");
    }
    case "plan": {
      const plan = plans.find((it) => planKey(it) === spot.key);
      return plan && nameOf(plan).replaceAll("`", "");
    }
    case "run":
      return plans.some((it) => planKey(it) === spot.key) ? "The test run" : undefined;
    case "round":
      return roundAt(spot.key, plans)?.name;
    case "film":
      return films.find((it) => filmKey(it) === spot.key)?.title;
    case "page":
      return pages.find((it) => pageKey(it) === spot.key)?.title;
    case "case":
      return cases.find((it) => caseKey(it) === spot.key)?.title;
    case "add":
      return "Add a plan";
    default:
      return undefined;
  }
}
