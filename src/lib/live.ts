// What a step's lines show while a test run does them.
import type { Part, Step } from "../planApi";
import type { Live } from "../testRunApi";
import type { Numbered } from "./numbers";
import { withRun } from "./testRun";

/** The numbers of the step that it's at: what's done, the one that's on now, and the ones that come later. What you did there
 *  yourself before doesn't count meanwhile. */
export function withLive(all: Numbered[], live: Live): Numbered[] {
  const fresh = all.map((it) => ({ ...it, ...(it.check && { check: { ...it.check, kept: undefined } }) }));
  const now = live.now?.command.trim();
  let isFound = !now;
  return withRun(fresh, { step: live.step, film: "", seconds: 0, picture: "", commands: live.commands, lines: 0, wrong: 0, errors: [] }).map((it) => {
    if (it.ran) return { ...it, live: "done" };
    const isNow = !isFound && it.text.trim() === now;
    isFound ||= isNow;
    return { ...it, live: isNow ? "now" : "later" };
  });
}

/** How a wait of the step stands: "done", or the moment when it's over. Undefined if it comes later. */
export function waitIn(step: Step, part: Part, live: Live | undefined): "done" | { until: string } | undefined {
  if (!live) return undefined;
  const index = step.parts.filter((it) => it.what === "wait").indexOf(part);
  if (index < live.waited) return "done";
  return index === live.waited && live.now && !live.now.command && live.now.until ? { until: live.now.until } : undefined;
}
