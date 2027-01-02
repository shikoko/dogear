import { useState } from "react";
import { left } from "./lib/plans";
import { goToStep, type Plan } from "./planApi";

/** Whether to show the page about the plan: until you begin, and when you go back to it. In a shared project you begin once
    nobody else can, so it also shows for one that somebody handed back. In one for everyone, others can. */
export function useIntro(plan: Plan, atEnd: boolean, reading: boolean) {
  const [begun, setBegun] = useState(plan.begun);
  const free = plan.shared && !plan.held;
  const [wasFree, setWasFree] = useState(free);
  const [intro, setIntro] = useState(!plan.begun || (free && !plan.each));
  if (free !== wasFree) {
    setWasFree(free);
    setIntro(free && !reading);
  }
  if (plan.begun !== begun) {
    setBegun(plan.begun);
    // You began in the small box, or there's a new version. That one only gets its page now if you had nothing left to do.
    if (plan.begun || atEnd) setIntro(!plan.begun);
  }
  return [intro && left(plan) > 0 && !plan.ended && !plan.archived && !plan.unreadable, setIntro] as const;
}

/** The step that's showing. The small box over the app can move it too, so it follows the plan. */
export function useStep(plan: Plan, change: (asked: Promise<void>) => Promise<boolean>) {
  const [on, setOn] = useState(plan.on);
  const [seen, setSeen] = useState(plan.on);
  /** Where you're going, until the plan says so too. Without it, a quick ← ← would jump back for a moment. */
  const [going, setGoing] = useState<string | null>(null);
  if (plan.on !== seen) {
    setSeen(plan.on);
    if (going === null || going === plan.on) setOn(plan.on);
  }
  function go(key: string) {
    setOn(key);
    setGoing(key);
    void change(goToStep(plan, key)).then(() => setGoing((now) => (now === key ? null : now)));
  }
  return [on, go] as const;
}
