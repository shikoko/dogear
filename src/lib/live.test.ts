import { expect, it } from "vitest";
import { part, step } from "../testPlan";
import type { Live } from "../testRunApi";
import { waitIn, withLive } from "./live";
import type { Numbered } from "./numbers";

const live = (rest: Partial<Live> = {}): Live => ({ project: "Town", name: "rain", step: "rain", commands: [], at: 1, of: 4, waited: 0, now: null, ...rest });
const STAT: Numbered = { text: "stat unit", runs: true };

it("says of each number whether it's done, on now or comes later, also of two that are the same", () => {
  const all: Numbered[] = [{ ...STAT }, { text: "bag", runs: true, check: { should: "1", kept: { command: "bag", said: "1", should: "1", right: true } } }, { ...STAT }];
  const states = (its: Partial<Live>) => withLive(all, live(its)).map((it) => it.live);
  expect(states({})).toEqual(["later", "later", "later"]);
  expect(states({ now: { command: "stat unit", place: false, until: null } })).toEqual(["now", "later", "later"]);
  const commands = [{ command: "stat unit" }];
  expect(states({ commands })).toEqual(["done", "later", "later"]);
  expect(states({ commands: [...commands, { command: "bag", said: "2", should: "1", right: false }], now: { command: "stat unit", place: false, until: null } })).toEqual(["done", "done", "now"]);
  // What you checked yourself before doesn't count meanwhile.
  expect(withLive(all, live())[1]?.check?.kept).toBeUndefined();
  expect(withLive(all, live({ commands: [...commands, { command: "bag", said: "2", should: "1", right: false }] }))[1]?.check?.kept?.right).toBe(false);
});

it("counts down only the wait that it's at", () => {
  const [first, second] = [part("wait", "10 s"), part("wait", "1 min")];
  const its = step("rain", { parts: [first, part("do", "", ["rain on"]), second] });
  const now = { command: "", place: false, until: "2027-01-02T17:00:00Z" };
  expect(waitIn(its, first, undefined)).toBeUndefined();
  expect([first, second].map((it) => waitIn(its, it, live({ now })))).toEqual([{ until: now.until }, undefined]);
  expect([first, second].map((it) => waitIn(its, it, live({ now, waited: 1 })))).toEqual(["done", { until: now.until }]);
  expect(waitIn(its, second, live({ waited: 1, now: { ...now, command: "rain is on" } }))).toBeUndefined();
});
