import type { Plan, Step } from "../planApi";
import { everyStep, isNeeded, neededIn } from "./ways";

// A step that checks several notes is one step for you, and each of its notes has an answer. The app gives one step for each
// note, one after another. These put them together, as plan_shared.rs does.

/** The steps there are to do, with one for each note. */
export const eachOf = (plan: Plan): Step[] => plan.sections.flatMap((section) => neededIn(plan, section));

/** The same, with the ones that somebody else does. */
export const eachToSee = (plan: Plan): Step[] => everyStep(plan).filter((step) => isNeeded(plan, step));

/** Each step once. The one for its first note stands for all of them. */
export const onceEach = (steps: Step[]): Step[] => steps.filter((step) => step.turn <= 1);

/** The same step for each of its notes. Only itself if it doesn't check several. */
export function forEachNote(plan: Plan, step: Step): Step[] {
  if (step.of < 2) return [step];
  const steps = everyStep(plan);
  const at = steps.findIndex((it) => it.key === step.key);
  return at < 0 ? [step] : steps.slice(at - step.turn + 1, at - step.turn + 1 + step.of);
}

/** The one that stands for it. */
export const wholeOf = (plan: Plan, step: Step): Step => forEachNote(plan, step)[0] ?? step;

/** The same, by its key. */
export function wholeKey(plan: Plan, key: string): string {
  const step = everyStep(plan).find((it) => it.key === key);
  return step ? wholeOf(plan, step).key : key;
}

/** Its notes without an answer. */
const openIn = (plan: Plan, step: Step) => forEachNote(plan, step).filter((it) => !plan.answers[it.key]);

/** Its notes that are ticked. */
export const tickedIn = (plan: Plan, step: Step) => forEachNote(plan, step).filter((it) => plan.answers[it.key]?.verdict === "done");

/** Where you start at it: the first note without an answer. */
export const startOf = (plan: Plan, step: Step): Step => openIn(plan, step)[0] ?? step;

/** What ticking it is for: every note without an answer. If each has one, it's for the note you're at. */
export function toTick(plan: Plan, here: Step): Step[] {
  const open = openIn(plan, here);
  return open.length > 0 ? open : [here];
}

/** What Undo takes back: what's wrong with the note you're at, or the tick, which was for all of them. */
export const toUndo = (plan: Plan, here: Step): Step[] =>
  plan.answers[here.key]?.verdict === "done" ? tickedIn(plan, here) : [here];

/** What the button to tick it says. `fix` is whether there's a fix to look at. `short` is for the small box, which has all of
 *  its keys on one line. */
export function tickSays(plan: Plan, here: Step, fix: boolean, short = false): string {
  const word = fix ? "fixed" : "done";
  const all = toTick(plan, here);
  if (all.length === 1 && all[0]?.key === here.key) return fix ? "Fixed" : "Done";
  return all.length === here.of ? `All ${word}` : `${short ? "Rest" : "The rest"} is ${word}`;
}

/** What the other button says. It's only ever about the note you're at. */
export function wrongSays(here: Step, fix: boolean, short = false): string {
  const word = fix ? "still wrong" : "wrong";
  if (here.of > 1) return short ? "This one isn't" : `This one is ${word}`;
  return `${word.charAt(0).toUpperCase()}${word.slice(1)}`;
}

/** The note above or below the one you're at. */
export function besideIt(plan: Plan, here: Step, by: 1 | -1): Step | undefined {
  const all = forEachNote(plan, here);
  return all[all.findIndex((it) => it.key === here.key) + by];
}
