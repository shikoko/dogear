import { useEffect, useState } from "react";
import { isOver, nameOf, needsOf, toLookAt } from "./lib/needs";
import type { Need, Step } from "./planApi";
import { type Found, lookAtNeeds, type Runs } from "./runApi";

/** You close a program or change the branch in another window, and it should say so when you're back. In milliseconds. */
const LOOK_EVERY = 1000;

export interface Needs {
  /** How this one is now. Null if that isn't known yet, and undefined if there's nothing to look at. */
  found: (need: Need) => Found | null | undefined;
  /** The commands it's for have run. */
  isOver: (need: Need) => boolean;
  /** Why this command can't start now. Empty if it can, as far as it's known. */
  missing: (command: string) => string;
  /** The same, for one that you pressed and that didn't start. */
  refused: (command?: string) => string;
}

/** What the commands of the step you're at need, looked at for as long as the step shows. `run` starts a command. */
export function useNeeds(
  project: string,
  step: Step | undefined,
  runs: Runs | null,
  run: (step: string, command: string) => Promise<void>,
): { needs: Needs; start: (step: string, command: string) => Promise<void> } {
  const [now, setNow] = useState<Record<string, Found>>({});
  /** The last one that you pressed and that didn't start. */
  const [pressed, setPressed] = useState({ step: "", command: "" });
  const again = pressed.step === step?.key ? pressed.command : "";
  const all = step ? toLookAt(step, runs, again) : [];
  const asked = JSON.stringify(all);

  const keep = (needs: Need[], found: Found[]) =>
    setNow((before) => {
      const after = { ...before, ...Object.fromEntries(needs.map((need, at) => [nameOf(need), found[at] as Found])) };
      return JSON.stringify(after) === JSON.stringify(before) ? before : after;
    });

  useEffect(() => {
    const needs = JSON.parse(asked) as Need[];
    if (needs.length === 0) return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let over = false;
    async function look() {
      // Nobody sees it while the window is hidden.
      const found = document.hidden ? null : await lookAtNeeds(project, needs).catch(() => null);
      if (over) return;
      if (found) keep(needs, found);
      timer = setTimeout(() => void look(), LOOK_EVERY);
    }
    void look();
    return () => {
      over = true;
      clearTimeout(timer);
    };
  }, [project, asked]);

  function missing(command: string): string {
    const found = step ? needsOf(step, command).map((need) => now[nameOf(need)]) : [];
    return found.flatMap((it) => (it && !it.met ? it.words : [])).join(" ");
  }

  /** Looks once more, as it can have changed a moment ago. The app does too, right before it starts a command. */
  async function start(key: string, command: string) {
    const needs = step ? needsOf(step, command) : [];
    if (needs.length > 0) {
      const found = await lookAtNeeds(project, needs);
      const isSo = found.every((it) => it.met);
      keep(needs, found);
      setPressed(isSo ? { step: "", command: "" } : { step: key, command });
      if (!isSo) return;
    }
    await run(key, command);
  }

  const needs: Needs = {
    found: (need) => (all.some((it) => nameOf(it) === nameOf(need)) ? (now[nameOf(need)] ?? null) : undefined),
    isOver: (need) => !!step && isOver(step, runs, again, need),
    missing,
    refused: (command = again) => {
      const why = command && command === again ? missing(command) : "";
      return why && `It didn't start. ${why}`;
    },
  };
  return { needs, start };
}
