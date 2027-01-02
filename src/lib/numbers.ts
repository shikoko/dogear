import type { Listed, Running } from "../api";
import type { Checked, Part, Plan, Step } from "../planApi";
import type { RanCommand } from "../testRunApi";
import { runsIn } from "./inApp";
import { numberedIn } from "./plans";
import { type Way, wayTo } from "./there";

/** A command, a place or a picture to take, with a number of its own. */
export interface Numbered {
  /** Empty for a picture. */
  text: string;
  /** The app does it by itself. If it doesn't, you paste it there. */
  runs: boolean;
  /** How to get there, for a place. */
  way?: Way;
  picture?: boolean;
  /** What it should say, and what it said the last time. */
  check?: Check;
  /** What came of it in a test run. */
  ran?: RanCommand;
}

export interface Check {
  should: string;
  /** Where that's kept. Nowhere on a page of the wiki, or at a test case. */
  at?: { plan: string; step: string };
  kept?: Checked | undefined;
}

/** What each number is for, from 1. It has the same ones as `commandsOf`, in the same order. `plan` is the one that the step is
 *  in, if it is. */
export function numbersOf(project: string, step: Step, checks: Listed | null | undefined, apps: Running[], plan?: Plan): Numbered[] {
  const run = (text: string) => ({ text, runs: runsIn(project, text, apps) });
  const go = (text: string) => {
    const way = wayTo(project, text, checks, apps);
    return { text, runs: way.goes, way };
  };
  // A branch or a commit's message can start with the same word as a command.
  const copy = (text: string) => ({ text, runs: false });
  const take = (text: string) => ({ text, runs: true, picture: true });
  const compare = (text: string, { text: should }: Part) => {
    const kept = plan?.checked?.[step.key]?.filter((it) => it.command === text && it.should === should).at(-1);
    return { ...run(text), check: { should, ...(plan && { at: { plan: plan.name, step: step.key } }), kept } };
  };
  const kinds: Partial<Record<Part["what"], (text: string, part: Part) => Numbered>> = { do: run, there: go, picture: take, check: compare };
  return [...step.commands.map(run), ...step.parts.flatMap((part) => numberedIn(part).map((text) => (kinds[part.what] ?? copy)(text, part)))];
}
