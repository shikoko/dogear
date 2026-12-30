import type { Listed, Running } from "../api";
import type { Part, Step } from "../planApi";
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
}

/** What each number is for, from 1. It has the same ones as `commandsOf`, in the same order. */
export function numbersOf(project: string, step: Step, checks: Listed | null | undefined, apps: Running[]): Numbered[] {
  const run = (text: string) => ({ text, runs: runsIn(project, text, apps) });
  const go = (text: string) => {
    const way = wayTo(project, text, checks, apps);
    return { text, runs: way.goes, way };
  };
  // A branch or a commit's message can start with the same word as a command.
  const copy = (text: string) => ({ text, runs: false });
  const take = (text: string) => ({ text, runs: true, picture: true });
  const kinds: Partial<Record<Part["what"], (text: string) => Numbered>> = { do: run, there: go, picture: take };
  return [...step.commands.map(run), ...step.parts.flatMap((part) => numberedIn(part).map(kinds[part.what] ?? copy))];
}
