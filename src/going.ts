import type { Listed, Status } from "./api";
import type { Case } from "./caseApi";
import type { Film } from "./filmApi";
import { keyOf as caseKey } from "./lib/cases";
import { keyOf as filmKey } from "./lib/films";
import { keyOf } from "./lib/notes";
import { keyOf as planKey } from "./lib/plans";
import { type Round, roundOf } from "./lib/rounds";
import { keyOf as pageKey } from "./lib/wiki";
import { goToStep, type Plan } from "./planApi";
import type { NoteLook } from "./useNoteLook";
import type { Places, Spot } from "./usePlaces";
import type { Page } from "./wikiApi";

interface From {
  places: Places;
  /** What's showing. */
  at: Spot;
  plans: Plan[];
  look: NoteLook;
  change: (asked: Promise<void>) => Promise<boolean>;
}

/** From these, a test plan is opened in the place of the test plans. From anything else you come back to where you were. */
const TO_PLANS: Spot["is"][] = ["home", "joined", "plans", "round", "plan", "add"];

/** Everywhere that a page can take you. */
export function goingFrom({ places, at, plans, look, change }: From) {
  function plan(it: Plan) {
    const spot: Spot = { is: "plan", key: planKey(it) };
    if (!TO_PLANS.includes(at.is)) return places.open(spot);
    const round = it.archived ? undefined : roundOf(it, plans.filter((other) => !other.archived));
    places.go("plans", ...(round ? [{ is: "round", key: round.key } as const] : []), spot);
  }
  return {
    plan,
    /** To the films of its test run, or to what one will do. If you came from there, that's the way back. */
    run: (it: Plan) => {
      const key = planKey(it);
      const below = places.opened.at(-2);
      if (at.is === "plan" && below?.is === "run" && below.key === key) places.back(places.opened.length - 1);
      else places.open({ is: "run", key });
    },
    /** Opens the plan. It's the one you're testing from then on, so the small box over the app shows it too. */
    goOn: async (it: Plan, step?: string) => {
      const went = change(goToStep(it, step ?? (it.begun ? it.on : "")));
      // The page starts at the step the plan is on.
      if (!step || (await went)) plan(it);
    },
    /** The small box over the app went on to this plan. If you're at another one here, it takes that one's place. */
    along: (it: Plan) => {
      const goes = (at.is === "plan" || at.is === "run") && at.key !== planKey(it);
      if (goes) plan(it);
      return goes;
    },
    round: ({ key }: Round) => places.go("plans", { is: "round", key }),
    addPlan: () => places.open({ is: "add" }),
    film: (it: Film) => (at.is === "home" ? places.go("films", { is: "film", key: filmKey(it) }) : places.open({ is: "film", key: filmKey(it) })),
    nextFilm: (it: Film) => places.swap({ is: "film", key: filmKey(it) }),
    /** To the film that a note is about, at its moment. */
    filmOf: (key: string, from: string) => places.open({ is: "film", key, from }),
    page: (it: Page) => places.open({ is: "page", key: pageKey(it) }),
    testCase: (it: Case) => places.open({ is: "case", key: caseKey(it) }),
    note: (it: Listed) => places.open({ is: "note", key: keyOf(it) }),
    /** From the page of the notes, so that the others there are one press away. */
    noteAmong: (among: Status, it: Listed) => places.open({ is: "note", key: keyOf(it), among }),
    nextNote: (among: Status | undefined, key: string) => places.swap(among ? { is: "note", key, among } : { is: "note", key }),
    /** Starts checking, at the first one that's left. */
    check: () => {
      look.onEverything();
      look.onTab("check");
      places.go("notes", { is: "note", key: "", among: "check" });
    },
    newNotes: () => {
      look.onEverything();
      look.onTab("new");
      places.go("notes");
    },
    place: places.go,
  };
}

export type Going = ReturnType<typeof goingFrom>;
