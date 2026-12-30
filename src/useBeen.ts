import { useSyncExternalStore } from "react";
import type { Plan, Step } from "./planApi";

/** Where the browser keeps it. The notebook and the small box have the same, also once the box was closed. */
const KEPT = "been";
const LAST = "did-last";

/** What you did at a step, by its numbers. */
export interface Been {
  /** You've been to this place. */
  has: (key: number) => boolean;
  /** You went there. `all` are the step's places: once you've been to each, it starts anew. */
  add: (key: number, all: number[]) => void;
  /** What you did last, or 0. A picture that you take then is of that. */
  last: () => number;
  did: (key: number) => void;
}

const read = (kept: string) => localStorage.getItem(kept) ?? "";

/** The browser tells the other window. This one is told below. */
function subscribe(changed: () => void) {
  window.addEventListener("storage", changed);
  return () => window.removeEventListener("storage", changed);
}

/** What's kept is one line for the step and one with the numbers. Only the last step you went somewhere at has them. */
const numbersIn = (kept: string, at: string) => (kept.startsWith(`${at}\n`) ? kept.slice(at.length + 1).split(",").map(Number) : []);

export function useBeen(plan: Plan, step: Step | undefined): Been {
  // To test again it's as new.
  const at = JSON.stringify([plan.project, plan.name, plan.version, step?.key, step?.again]);
  const now = numbersIn(useSyncExternalStore(subscribe, () => read(KEPT)), at);
  useSyncExternalStore(subscribe, () => read(LAST));
  function keep(kept: string, keys: number[]) {
    localStorage.setItem(kept, `${at}\n${keys.join(",")}`);
    window.dispatchEvent(new Event("storage"));
  }
  function add(key: number, all: number[]) {
    const before = numbersIn(read(KEPT), at);
    keep(KEPT, [...(all.every((it) => before.includes(it)) ? [] : before.filter((it) => it !== key)), key]);
  }
  return {
    has: (key) => now.includes(key),
    add,
    last: () => numbersIn(read(LAST), at)[0] ?? 0,
    did: (key) => keep(LAST, [key]),
  };
}
