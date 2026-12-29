import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Listed } from "../api";
import type { Held } from "../planApi";
import { plan } from "../testPlan";
import { howFar, ifTakenOver, nothingElse, sinceWhen, testedIn } from "./locks";
import { canTest, isTaken } from "./plans";

const NOW = new Date(2026, 2, 12, 16, 52);
const ago = (minutes: number) => NOW.getTime() - minutes * 60_000;
const held = (since: number, last: number, rest: Partial<Held> = {}): Held => ({ number: 2, name: "Ana", mine: false, since: ago(since), last: ago(last), lost: false, ...rest });

beforeEach(() => void vi.useFakeTimers({ now: NOW }));
afterEach(() => void vi.useRealTimers());

it("is taken while somebody else is on it and there's something left in it", () => {
  const theirs = plan({ held: held(47, 3) });
  expect([isTaken(theirs), canTest(theirs)]).toEqual([true, false]);
  expect(isTaken(plan({ held: held(47, 3, { mine: true }) }))).toBe(false);
  const done = Object.fromEntries(theirs.sections.flatMap((it) => it.steps).map((it) => [it.key, { verdict: "done" as const }]));
  expect([{ answers: done }, { ended: true }, { archived: true }].map((rest) => isTaken({ ...theirs, ...rest }))).toEqual([false, false, false]);
});

it("says since when, and when the last answer came", () => {
  // Some languages put a narrow space before PM.
  const said = (since: number, last: number) => sinceWhen(held(since, last)).replace(/\s/g, " ");
  expect(said(47, 3)).toMatch(/^Since (4:05 PM|16:05)\. The last answer was 3 minutes ago\.$/);
  expect(said(47, 47)).toMatch(/^Since \S+( PM)?\.$/);
  expect(said(24 * 60, 0)).toBe("Since yesterday. The last answer was just now.");
  expect(howFar(plan({ answers: { "Build it": { verdict: "done" } } }), held(24 * 60, 3))).toBe("Since yesterday, 1 of 5 steps done.");
});

it("says what happens if you take it over", () => {
  const one = plan({ answers: { "Build it": { verdict: "done" } } });
  expect(ifTakenOver(one, held(47, 3))).toBe("The last answer was 3 minutes ago, so they may still be testing. Their answer stays in the plan. They see that you took over.");
  // By then they've left it.
  expect(ifTakenOver(one, held(3000, 24 * 60))).toBe("The last answer was yesterday. Their answer stays in the plan. They see that you took over.");
  expect(ifTakenOver(plan(), held(2, 2))).toBe("They started it 2 minutes ago, so they may still be testing. They see that you took over.");
});

it("knows the notes that somebody else is testing", () => {
  const note = (project: string, id: string) => ({ project, id }) as Listed;
  const theirs = plan({ held: held(47, 3) });
  expect(testedIn([plan({ name: "other" }), theirs], note("Lantern", "bench"))).toBe(theirs);
  expect(testedIn([theirs], note("Lantern", "lamp")) ?? testedIn([theirs], note("Paint", "bench"))).toBeUndefined();
  expect(testedIn([{ ...theirs, held: null }], note("Lantern", "bench"))).toBeUndefined();
});

it("doesn't say that everything is tested while others are on the rest", () => {
  expect(nothingElse([plan({ held: held(47, 3) })], "Everything is tested.")).toBe("Somebody else is on every plan that's left.");
  expect(nothingElse([plan({ ended: true })], "Everything is tested.")).toBe("Everything is tested.");
});
