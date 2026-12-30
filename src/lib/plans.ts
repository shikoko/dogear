import type { Listed } from "../api";
import { type Answer, type Part, type Plan, planResults, type Step, toldResults } from "../planApi";
import { copyText } from "./clipboard";
import { othersAnswers, othersLeft, toChoose } from "./each";
import { eachOf, eachToSee, forEachNote, onceEach, startOf, wholeOf } from "./shared";
import { isForOther } from "./ways";

export const keyOf = (plan: Plan) => `${plan.project}/${plan.name}`;

/** The steps there are to do. One for another answer than yours isn't, and one that checks several notes is there once. */
export const stepsOf = (plan: Plan): Step[] => onceEach(eachOf(plan));

/** The same, with the ones that somebody else does. You come past those, and they don't count. */
export const stepsToSee = (plan: Plan): Step[] => onceEach(eachToSee(plan));

/** What to call it. Its branch can have many plans, so its title comes first. */
export const nameOf = (plan: Plan) => plan.title || plan.branch || plan.name;

/** What to call it in a list. A part starts with its number, because the end of a long title is cut off. */
export function inList(plan: Plan): string {
  const words = nameOf(plan);
  return plan.part && !/^\W*(part\s*)?\d/i.test(words) ? `${plan.part.number}. ${words}` : words;
}

export type State = Answer["verdict"] | "open";

/** What you said about a step, or about one note of a step that checks several. */
export const saidAt = (plan: Plan, { key }: Step): State => plan.answers[key]?.verdict ?? "open";

/** Where a step stands. One that checks several notes is open until each has an answer, and wrong if any of them is. */
export function stateOf(plan: Plan, step: Step): State {
  const all = forEachNote(plan, step).map((it) => saidAt(plan, it));
  return (["open", "wrong"] as const).find((state) => all.includes(state)) ?? saidAt(plan, step);
}

/** How many steps have no answer yet. */
export const left = (plan: Plan) => stepsOf(plan).filter((step) => stateOf(plan, step) === "open").length;

/** You're done with it, and somebody else who tests it isn't. */
export const waitsForOthers = (plan: Plan) => left(plan) === 0 && othersLeft(plan).length > 0;

/** Everyone who tests it is done, and doesn't say the same everywhere. */
export const isApart = (plan: Plan) =>
  !plan.ended && !plan.archived && !!plan.each?.apart.length && left(plan) === 0 && othersLeft(plan).length === 0;

/** Nobody has anything left to do in it, and an answer was chosen wherever you didn't agree. */
export const isFinished = (plan: Plan) =>
  (left(plan) === 0 || plan.each?.asked === false) && othersLeft(plan).length === 0 && toChoose(plan).length === 0;

/** Claude knows all that was said in it. */
const knowsAll = (plan: Plan) =>
  [...eachOf(plan).flatMap(({ key }) => plan.answers[key] ?? []), ...othersAnswers(plan)].every((it) => it.told);

/** There's something left to do, or to tell Claude. */
export const canEnd = (plan: Plan) => !isFinished(plan) || !knowsAll(plan);

/** The same, and you didn't end it, nor do newer ones replace it. One that can't be read needs you too. */
export const isGoing = (plan: Plan) => !plan.archived && (!!plan.unreadable || (!plan.ended && canEnd(plan)));

/** Its steps don't show yet, because Claude says that it isn't ready to be tested. */
export const isWaiting = (plan: Plan) => plan.notReady !== "" && !plan.unreadable && !plan.ended && !plan.archived && left(plan) > 0;

/** Somebody else is on it, so you can read it and not answer it. */
export const isTaken = (plan: Plan) => !!plan.held && !plan.held.mine && !plan.unreadable && !plan.ended && !plan.archived && left(plan) > 0;

/** There's a step to do now. */
export const canTest = (plan: Plan) =>
  isGoing(plan) && (left(plan) > 0 || (isApart(plan) && toChoose(plan).length > 0)) && !isWaiting(plan) && !isTaken(plan);

/** It's over, and Claude knows every answer. */
export const isTold = (plan: Plan) => (plan.ended || isFinished(plan)) && knowsAll(plan);

/** What the plan says about itself, under its title. */
export const introOf = ({ sections: [first] }: Plan): string => (first && !first.name ? first.about : "");

/** What a round is called, however it's written. plan_order.rs knows it the same way. */
export const roundKey = (plan: Plan) => `${plan.project}/${plan.round.toLowerCase().split(/\s+/).join(" ")}`;

/** The two say that they're in the same round. */
export const isBeside = (plan: Plan, other: Plan) => !!plan.round && !!other.round && roundKey(plan) === roundKey(other);

const numberOf = (plan: Plan) => plan.part?.number ?? 0;

/** What to go on with after a plan in a round, or one with a number: the next of them, or else one before it. `plans` are the project's, in order. */
export function nextPart(plan: Plan, plans: Plan[]): Plan | undefined {
  const goesWith = (it: Plan) => (plan.round ? isBeside(it, plan) : !!plan.part && !!it.part && !it.round);
  const others = plans.filter((it) => it !== plan && goesWith(it) && canTest(it));
  return others.find((it) => numberOf(it) > numberOf(plan)) ?? others[0];
}

/** How many steps have each answer. */
export function tally(plan: Plan): Record<State, number> {
  const found = { done: 0, wrong: 0, skipped: 0, open: 0 };
  for (const step of stepsOf(plan)) found[stateOf(plan, step)] += 1;
  return found;
}

/** Where to go from a step that somebody else does: the next one that's left, or else the first. Empty for the end. */
export function goOnWithout(plan: Plan, step: Step): string {
  const isLeft = (it: Step) => stateOf(plan, it) === "open";
  const all = stepsToSee(plan);
  const later = all.slice(all.indexOf(step) + 1).find(isLeft) ?? stepsOf(plan).find(isLeft);
  return later ? startOf(plan, later).key : "";
}

/** "Step 6 of 13", or "Question 1 of 2". Empty for one that somebody else does. */
export function placeOf(plan: Plan, step: Step): string {
  if (isForOther(plan, step)) return "";
  const ask = step.kind === "ask";
  const all = stepsOf(plan).filter((it) => !ask || it.kind === "ask");
  const { key } = wholeOf(plan, step);
  return `${ask ? "Question" : "Step"} ${all.findIndex((it) => it.key === key) + 1} of ${all.length}`;
}

export const sectionOf = (plan: Plan, step: Step) =>
  plan.sections.find((section) => section.steps.some((it) => it.key === step.key));

/** There's a fix to look at, or there was when you said that it's fixed. */
export const answerable = ({ note }: Listed) => !!note.fix && (note.status === "check" || note.status === "fixed");

/** The notes you made while testing it, the newest first. */
export const madeOn = (plan: Plan, notes: Listed[]) =>
  notes.filter((it) => it.project === plan.project && it.note.plan === plan.name);

/** The note was made at this step, whatever the step was called then. */
export const isAt = (step: Step, { note }: Listed) => step.key === note.step || step.was.includes(note.step ?? "");

/** Nobody says that it's fixed. */
const isToDo = ({ note }: Listed) => note.status === "new" || note.status === "claude";

/** The notes you made at a step that nobody has fixed yet, the oldest first. With any, Wrong doesn't ask why. */
export const notedAt = (plan: Plan, step: Step, notes: Listed[]): Listed[] =>
  (plan.noted[step.key] ?? []).flatMap((id) => notes.find((it) => it.project === plan.project && it.id === id && isToDo(it)) ?? []);

/** What you say is wrong goes in this note, as you've said it about its fix before. */
export const wentBack = ({ note }: Listed) => note.status === "claude" && !note.fix && !!note.stillWrong?.length;

/** The notes that go along with the results, each with the step it's about: what's wrong now, and what you noted on the way. */
export function alongWith(plan: Plan, notes: Listed[]): { note: Listed; step: string }[] {
  const steps = eachOf(plan);
  const numbers = new Map(stepsOf(plan).map((step, index) => [step.key, index + 1]));
  return notes.flatMap((note) => {
    const madeHere = note.note.plan === plan.name;
    const wrong = steps.find((step) => step.note === note.id && saidAt(plan, step) === "wrong");
    if (!wrong && !(madeHere && isToDo(note))) return [];
    const at = madeHere ? steps.find((step) => isAt(step, note)) : wrong;
    const aside = madeHere && !note.note.step ? "Not about a step" : "";
    return [{ note, step: at ? `Step ${numbers.get(wholeOf(plan, at).key)}` : aside }];
  });
}

/** What you typed at a step and haven't saved, by the steps' keys. */
export const draftAt = (drafts: Record<string, string>, step: Step | undefined) =>
  step && [step.key, ...step.was].map((key) => drafts[key]).find((text) => text !== undefined);

/** Copies how it went for Claude, and only then writes down that Claude knows. */
export async function copyResults(plan: Plan): Promise<void> {
  const results = await planResults(plan);
  await copyText(results.text);
  await toldResults(plan, results.notes);
}

/** What to call a step. */
export const titleOf = (step: Step) => step.title || step.text;

/** What has a number in a part, for the small box. A picture to take is one, without words. A command that Dogear can run has none. */
export const numberedIn = (part: Part): string[] => (part.what === "run" ? [] : part.what === "picture" ? [""] : part.commands);

/** Everything there is to copy, to go to or to take a picture of in it, in the order it's needed. */
export const commandsOf = (step: Step): string[] => [...step.commands, ...step.parts.flatMap(numberedIn)];

/** What goes with the parts before it: the next thing to see, the command to run for something to do, where to go for it, or
 *  a picture of it. */
const goesWith = (part: Part, first: Part, last: Part) =>
  (part.what === "see" && first.what === "see") ||
  (part.what === "needs" && first.what === "needs") ||
  (part.what === "run" && (first.what === "do" || first.what === "run")) ||
  (part.what === "picture" && !part.text && first.what === "do") ||
  // After a command, the place is what comes next.
  (part.what === "there" && (last.what === "there" || (last.what === "do" && last.commands.length === 0)));

/** Its parts, with the ones that go together in one line. */
export function linesOf(step: Step): [Part, ...Part[]][] {
  const lines: [Part, ...Part[]][] = [];
  for (const part of step.parts) {
    const line = lines.at(-1);
    if (line && goesWith(part, line[0], line.at(-1) ?? line[0])) line.push(part);
    else lines.push([part]);
  }
  return lines;
}

/** The number of the first command of this part, from 1. */
export const keyAt = (step: Step, part: Part): number =>
  step.commands.length + step.parts.slice(0, step.parts.indexOf(part)).flatMap(numberedIn).length + 1;

/** How long the step takes, if it waits only once. */
export function onlyWait(step: Step): Part | undefined {
  const waits = step.parts.filter((part) => part.what === "wait");
  return waits.length === 1 ? waits[0] : undefined;
}

/** The note it checks. */
export const checkedAt = (plan: Plan, step: Step, notes: Listed[]) =>
  notes.find((it) => it.project === plan.project && it.id === step.note);

/** The notes that say what's wrong at a step: the one it checks, with the others you made there if none of them has a fix. */
export function whyWrong(plan: Plan, step: Step, notes: Listed[]): Listed[] {
  const checks = checkedAt(plan, step, notes);
  const noted = saidAt(plan, step) === "wrong" ? notedAt(plan, step, notes) : [];
  return !checks || noted.includes(checks) ? noted : [checks];
}

/** There's a fix to look at, for any of the notes it checks. */
export const hasFix = (plan: Plan, step: Step, notes: Listed[]) =>
  forEachNote(plan, step).some((it) => {
    const its = checkedAt(plan, it, notes);
    return !!its && answerable(its);
  });

/** The start of what you said in a note that's deleted. Its name has that: "2026-12-24 184210 the-bench-blocks-the-door". */
export function saidIn(id: string): string {
  const words = /^[\d-]+ \d+ (\S+)/.exec(id)?.[1]?.split("-") ?? [];
  // The name has six words at most.
  return words.length > 0 ? capital(words.join(" ")) + (words.length < 6 ? "" : "…") : id;
}

/** One without words goes by its commands. */
const inCommands = (step: Step) =>
  [...step.commands, ...step.parts.flatMap(({ what, commands }) => (what === "there" ? ["Go there"] : what === "picture" ? ["Take picture"] : commands))].join(", ");

/** A step in a few words. */
export const wordsOf = (step: Step): string => titleOf(step).replaceAll("`", "") || inCommands(step);

/** What a step says about itself in a list of them. */
export const SAID = { done: "Done", wrong: "Wrong", skipped: "Skipped", stop: "Stop", ask: "Question", again: "Test again", open: "" };

/** It has to be tested again, or one of its notes has. */
export const isAgain = (plan: Plan, step: Step) => forEachNote(plan, step).some((it) => plan.before[it.key]);

export function kindOf(plan: Plan, step: Step): keyof typeof SAID {
  const state = stateOf(plan, step);
  if (state !== "open") return state;
  if (step.kind !== "step") return step.kind;
  return isAgain(plan, step) ? "again" : "open";
}

export const capital = (words: string) => words.charAt(0).toUpperCase() + words.slice(1);

/** A step's words, with what's between backticks apart. */
export const inParts = (text: string) =>
  text.split("`").length % 2 === 1
    ? text.split("`").map((words, index) => ({ words, code: index % 2 === 1 }))
    : [{ words: text, code: false }];
