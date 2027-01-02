import type { Listed, Running } from "../api";
import type { Checked, Part, Plan, Step } from "../planApi";
import type { RanCommand } from "../testRunApi";
import { runsIn } from "./inApp";
import { numberedIn } from "./plans";
import { sureOf } from "./startsOver";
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
  /** What you say yes to before the app gets it. */
  sure?: string;
  /** One press does it this many times. */
  times?: number;
  /** What came of it in a test run. */
  ran?: RanCommand;
  /** A run is at the step: it did this already, it does it now, or it comes to it later. */
  live?: "done" | "now" | "later";
}

export interface Check {
  /** Empty if it's only written down. */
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
  const give = (text: string) => {
    const sure = sureOf(step, text);
    return { ...run(text), ...(sure && { sure }) };
  };
  // By hand, each press asks once whether it's so by now.
  const wait = (text: string) => ({ ...run(text), check: { should: "yes" } });
  const repeat = (text: string, { times = 1 }: Part) => ({ ...give(text), times });
  const kinds: Partial<Record<Part["what"], (text: string, part: Part) => Numbered>> = { do: give, there: go, picture: take, check: compare, write: compare, until: wait, repeat };
  return [...step.commands.map(give), ...step.parts.flatMap((part) => numberedIn(part).map((text) => (kinds[part.what] ?? copy)(text, part)))];
}
