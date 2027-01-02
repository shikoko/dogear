import { useState } from "react";
import type { Running } from "./api";
import { allOf, type Does, doesIn, isGoing, isOpen, partedAt, questionsOf } from "./lib/testRun";
import type { Plan, Step } from "./planApi";
import { startTestRun, stopTestRun } from "./testRunApi";
import { type Asking, useSure } from "./useSure";

/** Dogear does the step you're on by itself: first you see what it will do, and then it's on. */
export interface Alone {
  /** It's going on now. */
  isOn: boolean;
  /** The app is there to do it in. */
  isOpen: boolean;
  does: Does;
  /** The commands that the app doesn't run. */
  left: string[];
  /** What the step changes, and you haven't said yes to it yet. */
  asking: Asking | undefined;
  start: () => void;
  stop: () => void;
  onNotNow: () => void;
}

/** What a step shows while Dogear does it, or is about to. `ask` shows it first, and is only there if there's something to do. */
export function useAlone(plan: Plan, step: Step | undefined, running: Running[], change: (asked: Promise<void>) => Promise<boolean>) {
  /** The key of the step you asked it for. At any other it's gone. */
  const [asked, setAsked] = useState("");
  const does = doesIn(plan.project, running);
  const shows = !!step && asked === step.key;
  const sure = useSure(shows ? questionsOf([step], does) : [], () => step && void change(startTestRun(plan, allOf([step], does), step.key)).then((started) => started && setAsked("")));
  if (!step) return { alone: undefined, ask: undefined };
  const isOn = isGoing(plan.run) && plan.run?.on === step.key;
  const alone: Alone = {
    isOn,
    isOpen: isOpen(plan.project, running),
    does,
    left: partedAt(step, does).left,
    asking: sure.asking,
    start: sure.press,
    stop: () => void change(stopTestRun()),
    onNotNow: () => setAsked(""),
  };
  const can = !isGoing(plan.run) && allOf([step], does).length > 0;
  return { alone: isOn || (can && shows) ? alone : undefined, ask: can ? () => setAsked(step.key) : undefined };
}
