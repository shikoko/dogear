import type { Need, Step } from "../planApi";
import type { Runs } from "../runApi";
import { runOf, toRun } from "./runs";

/** Two needs that say the same are the same one. */
export const nameOf = ({ kind, name, program }: Need) => [kind, name, program].join("\n");

/** What this command of the step needs: all that's written above it. plan_before.rs says the same, and decides. */
export function needsOf(step: Step, command: string): Need[] {
  const at = step.parts.map((part) => part.what === "run" && part.commands.includes(command)).lastIndexOf(true);
  return step.parts.slice(0, Math.max(at, 0)).flatMap((part) => part.need ?? []);
}

/** The commands that can still be started. One that you pressed again can too. */
const waiting = (step: Step, runs: Runs | null, pressed: string) =>
  toRun(step).filter((command) => command === pressed || !["worked", "running"].includes(runOf(runs, step, command)?.state ?? ""));

/** What has to be looked at, for the commands that can still be started. */
export function toLookAt(step: Step, runs: Runs | null, pressed: string): Need[] {
  const all = waiting(step, runs, pressed).flatMap((command) => needsOf(step, command));
  return [...new Map(all.map((need) => [nameOf(need), need])).values()];
}

/** The commands it was for have run, so it doesn't matter any more. */
export const isOver = (step: Step, runs: Runs | null, pressed: string, need: Need) =>
  toRun(step).some((command) => needsOf(step, command).includes(need)) &&
  !toLookAt(step, runs, pressed).some((it) => nameOf(it) === nameOf(need));

/** What has to be so, as long as it isn't known whether it is. */
export function wanted({ kind, name }: Need): string {
  if (kind === "closed") return `${name} has to be closed.`;
  return kind === "branch" ? `The code has to be on ${name}.` : `The code has to be at commit ${name.slice(0, 7)}.`;
}
