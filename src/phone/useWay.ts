import { useEffect, useState } from "react";

/** Where the bar at the bottom goes. */
export type Place = "home" | "notes" | "plans" | "wiki" | "cases";

/** Something that was opened, by its key. */
export type Spot = { is: "note" | "plan" | "round" | "page" | "case"; key: string } | { is: "new-note" | "phone" };

interface Way {
  place: Place;
  /** What was opened from it, one from the other. The last one shows. */
  opened: Spot[];
  /** What's one step back in the browser is where this was opened from. */
  isUnder: boolean;
}

const START: Way = { place: "home", opened: [], isUnder: false };
const read = (state: unknown): Way => (state && typeof state === "object" && "place" in state ? (state as Way) : START);

/** Where you are. The browser keeps the way, so that a swipe from the edge of the iPhone goes back, too. */
export function useWay() {
  const [way, setWay] = useState(() => read(history.state));
  useEffect(() => {
    const onBack = (event: PopStateEvent) => setWay(read(event.state));
    window.addEventListener("popstate", onBack);
    return () => window.removeEventListener("popstate", onBack);
  }, []);

  function put(next: Way, instead = false) {
    if (instead) history.replaceState(next, "");
    else history.pushState(next, "");
    setWay(next);
  }
  const { place, opened, isUnder } = way;
  return {
    place,
    opened,
    /** To a place, or to something in it. */
    go: (to: Place, ...spots: Spot[]) => put({ place: to, opened: spots, isUnder: false }),
    /** From what's showing, so that the way back is here. */
    open: (spot: Spot) => put({ place, opened: [...opened, spot], isUnder: true }),
    /** In the place of what's showing. */
    swap: (spot: Spot) => put({ place, opened: [...opened.slice(0, -1), spot], isUnder }, true),
    back: () => (isUnder ? history.back() : put({ place, opened: opened.slice(0, -1), isUnder: false }, true)),
  };
}

export type Around = ReturnType<typeof useWay>;
