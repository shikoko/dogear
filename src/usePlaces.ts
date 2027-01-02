import { useState } from "react";
import type { Status } from "./api";

/** Where the menu goes. */
export type Place = "home" | "notes" | "plans" | "films" | "wiki" | "cases" | "people" | "statistics";

/** Where a way starts. "You're in" is in the place of a new project's Home. */
export type Start = Place | "joined";

/** Something that was opened, or a place. Only what shows can be a place. */
export type Spot =
  | { is: Start | "add" }
  /** `among` is the page of the notes that it was opened from, so you can go on to the next one there. */
  | { is: "note"; key: string; among?: Status }
  /** A run is of a test plan, and has its key. */
  | { is: "plan" | "run" | "round" | "page" | "case"; key: string }
  /** `from` is the note that it was opened from. */
  | { is: "film"; key: string; from?: string };

/** As far back as anyone goes. */
const LONGEST = 30;

const isSame = (a: Spot | undefined, b: Spot) => JSON.stringify(a) === JSON.stringify(b);

/** The way to what's showing: a place, then what was opened from it, one from the other. Only the last one shows, and going
 *  back shows the one before it. */
export function usePlaces() {
  const [{ start, opened }, setWay] = useState<{ start: Start; opened: Spot[] }>({ start: "home", opened: [] });
  return {
    start,
    opened,
    /** To a place, or to something in it. */
    go: (start: Start, ...opened: Spot[]) => setWay({ start, opened }),
    /** From what's showing, so that the way back is here. */
    open: (spot: Spot) => setWay(({ start, opened }) => ({ start, opened: isSame(opened.at(-1), spot) ? opened : [...opened, spot].slice(-LONGEST) })),
    /** In the place of what's showing. */
    swap: (spot: Spot) => setWay(({ start, opened }) => ({ start, opened: [...opened.slice(0, -1), spot] })),
    /** To the one with this many opened before and with it. */
    back: (count: number) => setWay(({ start, opened }) => ({ start, opened: opened.slice(0, count) })),
  };
}

export type Places = ReturnType<typeof usePlaces>;
