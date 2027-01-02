// What a test run does by itself at each step, and what's left for your hands. The same as in test_run_steps.rs.
import { convertFileSrc } from "@tauri-apps/api/core";
import type { Part, Plan, Section, Step } from "../planApi";
import type { RanStep, TestRun } from "../testRunApi";
import { inFolder } from "./notes";
import type { Numbered } from "./numbers";
import { linesOf } from "./plans";
import { neededIn } from "./ways";

/** What a run gives to the app at a step, in its order. */
export interface ToDo {
  command: string;
  place: boolean;
  should?: string;
}

const KINDS: Part["what"][] = ["do", "there", "check"];

export function toDoAt(step: Step): ToDo[] {
  const own = step.commands.map((command) => ({ command, place: false }));
  const parts = step.parts.filter((part) => KINDS.includes(part.what));
  return [...own, ...parts.flatMap(({ what, text, commands }) => commands.map((command) => ({ command, place: what === "there", ...(what === "check" && { should: text }) })))];
}

/** What the step asks of you that the run doesn't do. "Go to the baker" with a place under it is something it does. */
export const byHand = (step: Step): string[] =>
  linesOf(step).flatMap((line) => {
    const goes = line.some((part) => part.what === "there");
    return line.flatMap(({ what, text, commands, menu }) => (what === "menu" ? [menu.join(" > ")] : what === "do" && commands.length === 0 && !goes ? [text] : what === "run" ? commands : []));
  });

export const ranAt = (run: TestRun | undefined, step: Step): RanStep | undefined => run?.steps.find((it) => it.step === step.key);

/** The steps of a section, each once: one can check several notes. */
export const onceIn = (plan: Plan, section: Section) => neededIn(plan, section).filter((step) => step.turn <= 1);

/** The steps that it does, and the ones it leaves out. */
export function partedIn(plan: Plan) {
  const all = plan.sections.flatMap((section) => onceIn(plan, section));
  return { runs: all.filter((step) => toDoAt(step).length > 0), skipped: all.filter((step) => toDoAt(step).length === 0) };
}

/** Every command and place of it, in order. */
export const allOf = (plan: Plan) => partedIn(plan).runs.flatMap((step) => toDoAt(step).map(({ command }) => command));

export const isGoing = (run: TestRun | undefined) => !!run && !run.ended;

export const wrongIn = (ran: RanStep) => ran.commands.filter((it) => it.right === false || !!it.refused);

/** Where the page can load a file of the run from. */
export const fileOf = (run: TestRun, file: string) => convertFileSrc(inFolder(run, file));

/** A step's numbers, with what came of each in the run. What you've checked yourself counts before that. */
export function withRun(all: Numbered[], ran: RanStep | undefined): Numbered[] {
  const left = [...(ran?.commands ?? [])];
  return all.map((it) => {
    const index = it.picture ? -1 : left.findIndex(({ command }) => command === it.text);
    const [one] = index < 0 ? [] : left.splice(index, 1);
    if (!one) return it;
    const { command, said = "", should = "", right } = one;
    return { ...it, ran: one, ...(it.check && right !== undefined && { check: { ...it.check, kept: it.check.kept ?? { command, said, should, right } } }) };
  });
}
