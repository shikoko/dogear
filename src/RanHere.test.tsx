import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import { isNews, leftAt } from "./lib/testRun";
import type { Answer } from "./planApi";
import { RanHere } from "./RanHere";
import { part, plan, step } from "./testPlan";
import { ran, testRun } from "./testRuns";
import type { RanStep, TestRun } from "./testRunApi";

const RAIN = step("Rain", { parts: [part("there", "", ["go square"]), part("do", "Turn on the numbers", ["fps on"]), part("do", "Stand still, and make a note"), part("wait", "5 s"), part("do", "Turn them off", ["fps off"])] });
const DONE = [{ command: "go square", place: true }, { command: "fps on" }, { command: "fps off" }];
const said = () => screen.getByRole("status").textContent?.trim();
function show(rest: Partial<RanStep>, run: Partial<TestRun> = {}, props: { inBox?: boolean; yours?: boolean } = {}) {
  cleanup();
  const its = ran("Rain", rest);
  render(<RanHere step={RAIN} run={testRun([its], run)} ran={its} app="Lantern" yours {...props} />);
}

afterEach(cleanup);

it("says that it's over, what it did, and what's left for you", () => {
  show({ commands: DONE });
  expect(said()).toBe("Dogear is done with this stepIt went there, ran 2 commands and filmed it.Left for youStand still, and make a noteOnce you've done that, look at the film, and say Done or Wrong. Dogear never does that for you.");
  show({ commands: DONE }, {}, { inBox: true });
  expect(said()).toContain("Once you've done that, say Done or Wrong. The film is in the notebook.");
  show({ commands: DONE, film: "" }, {}, { yours: false });
  expect(said()).toBe("Dogear is done with this stepIt went there and ran 2 commands.Left for youStand still, and make a note");
});

it("says why it ended early, and what it didn't get to", () => {
  show({ commands: DONE.slice(0, 1) }, { cut: "stopped" });
  expect(said()).toContain("Dogear didn't finish this stepYou stopped it. Before that, it went there and filmed it.");
  expect(screen.getAllByRole("listitem").map((it) => it.textContent)).toEqual(["Turn on the numbers (fps on)", "Stand still, and make a note", "Turn them off (fps off)"]);
  show({ commands: [], film: "" }, { cut: "closed" });
  expect(said()).toContain("this stepLantern closed.Left for you");
});

it("says that something went wrong, and doesn't leave to you what the app refused", () => {
  show({ commands: [DONE[0]!, { command: "fps on", refused: "Not now" }, DONE[2]!] });
  expect(said()).toContain("It went there, ran 1 command and filmed it.Something went wrong. It's in red below.");
  expect(screen.getAllByRole("listitem")).toHaveLength(1);
});

it("is there until you've said how the step went, and again after another run of it", () => {
  const its = (run: TestRun, answer?: Partial<Answer>, before?: Partial<Answer>) =>
    isNews({ ...plan({ sections: [{ name: "", about: "", steps: [RAIN] }], answers: answer ? { Rain: { verdict: "done", ...answer } } : {}, before: before ? { Rain: { verdict: "done", ...before } } : {} }), run }, RAIN);
  const run = testRun([ran("Rain")], { of: ["Rain"], part: true });
  const [earlier, later] = [{ at: "2026-12-24T11:00:00Z" }, { at: "2026-12-24T13:00:00Z" }];
  expect([its(run), its(run, later), its(run, earlier), its(run, {}), its(run, undefined, later), its(run, undefined, earlier)]).toEqual([true, false, true, false, false, true]);
  // A run of another step is over since.
  expect([its({ ...run, of: ["Bread"] }), its({ ...run, of: ["Bread"] }, earlier)]).toEqual([true, false]);
  expect([its({ ...run, ended: "" }), its({ ...run, steps: [] })]).toEqual([false, false]);
  expect(leftAt(RAIN, undefined)).toEqual([]);
});
