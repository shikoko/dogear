import { useEffect, useRef, useState } from "react";
import { runInApp, takeMeTo } from "./api";
import { actionsOf, placeOf } from "./lib/wiki";
import type { Action, Page } from "./wikiApi";

/** How long a button shows that it worked, in milliseconds. */
const SHOWS = 1600;

/** The number of T, which only takes you to the page's place. The buttons have 1 to 9. */
export const PLACE = 0;

export interface Buttons {
  all: Action[];
  /** The page has a place to go to. */
  goes: boolean;
  went: (key: number) => "running" | "worked" | undefined;
  /** Which one stopped, and why. */
  stopped: { key: number; why: string } | null;
  /** The one that asks whether you're sure. */
  asking: { key: number; action: Action } | null;
  press: (key: number) => void;
  /** What you say to its question. */
  answer: (yes: boolean) => void;
}

/** The buttons of a page. Each does its lines one after another, and stops at the first that the app can't do. Nothing is
 *  kept of it, so you can press it as often as you like. `stays` is for the small box, which stays open. */
export function useActions(page: Page, stays: boolean): Buttons {
  const [now, setNow] = useState<Record<number, "running" | "worked" | undefined>>({});
  const [stopped, setStopped] = useState<Buttons["stopped"]>(null);
  const [asking, setAsking] = useState<number | null>(null);
  /** They run one after another, however quickly you press. */
  const before = useRef<Promise<void>>(Promise.resolve());
  const timers = useRef(new Set<number>());
  useEffect(() => {
    const all = timers.current;
    return () => all.forEach((timer) => window.clearTimeout(timer));
  }, []);

  const all = actionsOf(page);
  const place = placeOf(page);
  const actionAt = (key: number): Action | undefined => (key === PLACE ? place && { name: "Go there", sure: "", does: [place] } : all[key - 1]);
  const say = (key: number, went?: "running" | "worked") => setNow((all) => ({ ...all, [key]: went }));

  async function run(key: number, { does, sure }: Action) {
    try {
      for (const { command, goes } of does) await (goes ? takeMeTo(page.project, command, stays) : runInApp(page.project, command, !!sure));
    } catch (reason) {
      say(key);
      setStopped({ key, why: String(reason) });
      return;
    }
    say(key, "worked");
    const timer = window.setTimeout(() => {
      timers.current.delete(timer);
      setNow((all) => (all[key] === "worked" ? { ...all, [key]: undefined } : all));
    }, SHOWS);
    timers.current.add(timer);
  }

  function start(key: number, action: Action) {
    setStopped(null);
    say(key, "running");
    before.current = before.current.then(() => run(key, action));
  }

  function press(key: number) {
    const action = actionAt(key);
    if (!action || now[key] === "running") return;
    setAsking(null);
    if (!action.sure) return start(key, action);
    setStopped(null);
    setAsking(key);
  }

  const asked = asking === null ? undefined : actionAt(asking);
  return {
    all,
    goes: !!place,
    went: (key) => now[key],
    stopped,
    asking: asking !== null && asked ? { key: asking, action: asked } : null,
    press,
    answer: (yes) => {
      setAsking(null);
      if (yes && asking !== null && asked) start(asking, asked);
    },
  };
}
