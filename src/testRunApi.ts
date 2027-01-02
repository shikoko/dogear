// What the windows ask the app about a test run: Dogear does the steps of a test plan by itself, and films each. The shapes
// match test_run.rs.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Plan } from "./planApi";
import type { Line } from "./runApi";

/** A command that the run gave to the app, or a place it went to, and what came of it. */
export interface RanCommand {
  command: string;
  /** It's a place, so nobody reads the command. */
  place?: boolean;
  /** Why the app didn't do it. */
  refused?: string;
  said?: string;
  /** For a check: what it should say, and whether it did. */
  should?: string;
  right?: boolean;
  /** What it said is there to be read. */
  written?: boolean;
  /** How many seconds it took until it said yes. */
  waited?: number;
  /** How many times the app did it, if it was to be done several times. */
  times?: number;
}

/** The files are by their names, in the run's folder. */
export interface RanStep {
  /** The key of the step. */
  step: string;
  /** The app's, if it's from an earlier run in another version. */
  version?: string;
  /** Empty if there's none. */
  film: string;
  seconds: number;
  /** How the step ended. */
  picture: string;
  /** Why there's no film. */
  unfilmed?: string;
  commands: RanCommand[];
  /** The commands that it left out, as the app doesn't run them for Dogear. */
  left?: string[];
  /** How much the app wrote in its log meanwhile. */
  lines: number;
  /** How many of those lines say error, and the first ones. */
  wrong: number;
  errors: Line[];
  /** How many frames the app drew in a second, on average and in the slowest one. Only if it says so. */
  speed?: { usual: number; lowest: number };
}

export interface TestRun {
  at: string;
  /** Empty while it goes on. */
  ended: string;
  version: string;
  /** The step it's at, or the last one it was at. */
  on: string;
  /** The keys of the steps that it does. One from before Dogear kept that doesn't have them. */
  of?: string[];
  /** You only chose those, so what the other steps have is from an earlier run. */
  part?: boolean;
  /** Its steps are over, and the app is bringing your story back. */
  back?: boolean;
  steps: RanStep[];
  /** Why it ended before its last step. The app closed, or didn't answer any more, or you stopped it or closed Dogear. */
  cut?: "closed" | "hung" | "stopped" | "quit";
  /** Who started it, by their number in a shared project. */
  by?: number;
  folder: string;
}

/** What it's doing right now (run_live.rs). */
export interface Live {
  project: string;
  name: string;
  /** The step that it's at. */
  step: string;
  /** What came of what it did there so far, in order. */
  commands: RanCommand[];
  /** Which of its things it's at, from 1, and how many there are. 0 before the first. */
  at: number;
  of: number;
  /** How many of the step's waits are over. */
  waited: number;
  /** Nothing between two things. A wait has no command, and `until` is when that's over, or when it gives up asking. */
  now: { command: string; place: boolean; until: string | null } | null;
}

type Which = Pick<Plan, "project" | "name">;
const which = ({ project, name }: Which) => ({ project, name });

/** Goes through its steps in the app, or through only this one, and films them. Only for when you press the button. `seen` is
 *  every command and place that's on the page, the ones for your story, and the questions that you said yes to, so nothing
 *  else can run. With `inBox` you see in the small box that it's over, and not in the notebook. */
export const startTestRun = (plan: Which, seen: string[], step?: string, inBox = false) => invoke<void>("start_test_run", { ...which(plan), step, seen, inBox });
export const runLive = () => invoke<Live | null>("run_live");
export const onRunLive = (then: () => void) => listen("run-live", then);
export const stopTestRun = () => invoke<void>("stop_test_run");
/** What the app wrote in its log at a step: up to 2,000 lines, from a few before the first error. */
export const printedInRun = (plan: Which, step: string) => invoke<Line[]>("printed_in_run", { ...which(plan), step });
