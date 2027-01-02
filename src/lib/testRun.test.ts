import { expect, it, vi } from "vitest";
import type { Step } from "../planApi";
import { noteSteps, part, plan, step, ways } from "../testPlan";
import { ran, testRun } from "../testRuns";
import type { Numbered } from "./numbers";
import { allOf, byHand, fileOf, partedIn, withRun } from "./testRun";

vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset:${path}` }));

const planOf = (...steps: Step[]) => plan({ sections: [{ name: "", about: "", steps }] });
const BUY = step("Buy a loaf", {
  commands: ["bag clear"],
  parts: [part("run", "", ["npm run build"]), part("do", "Buy it", ["shop buy bread"]), part("there", "", ["go bakery"]), part("do", "Talk to Ana"), part("check", "1", ["bag count bread"]), part("see", "Ana waves")],
});

it("gives the app its commands and places in order, and none for a terminal", () => {
  const lamps = planOf(BUY, step("Look up", { parts: [part("run", "", ["git pull"]), part("see", "Clouds")] }));
  expect(allOf(lamps)).toEqual(["bag clear", "shop buy bread", "go bakery", "bag count bread"]);
  expect(partedIn(lamps).skipped.map((it) => it.key)).toEqual(["Look up"]);
  expect(byHand(BUY)).toEqual(["npm run build", "Talk to Ana"]);
});

it("doesn't leave out what a place does", () => {
  const parts = [part("do", "Go to the harbour"), part("there", "", ["go harbour"]), part("do", "Look around"), part("do", "Make it night", ["day 22:00"]), part("there", "", ["go bakery"]), part("do", "Build it"), part("run", "", ["npm run build"])];
  expect(byHand(step("Walk", { parts }))).toEqual(["Look around", "Build it", "npm run build"]);
});

it("does a step for several notes once, and leaves out what depends on an answer", () => {
  const twice = noteSteps("Walk", ["bench", "lamp"], { commands: ["go square"] });
  const asking = ways().map((it) => ({ ...it, commands: [it.key] }));
  expect(allOf(planOf(...twice, ...asking))).toEqual(["go square", "Build it", "Walk in the rain"]);
});

it("says at each number what came of it, and what you checked yourself counts first", () => {
  const number = (text: string, rest: Partial<Numbered> = {}): Numbered => ({ text, runs: true, ...rest });
  const all = [number("bag clear"), number("bag clear"), number("coins", { check: { should: "16" } })];
  const commands = [{ command: "bag clear", refused: "It's full" }, { command: "bag clear" }, { command: "coins", should: "16", said: "12", right: false }];
  const [first, second, coins] = withRun(all, ran("buy", { commands }));
  expect([first?.ran?.refused, second?.ran?.refused, coins?.check?.kept?.said]).toEqual(["It's full", undefined, "12"]);
  const kept = { command: "coins", should: "16", said: "16", right: true };
  expect(withRun([number("coins", { check: { should: "16", kept } })], ran("buy", { commands }))[0]?.check?.kept).toBe(kept);
  expect(withRun(all, undefined)).toEqual(all);
});

it("finds its files in the run's folder", () => {
  expect(fileOf(testRun([], { folder: "C:\\Dogear\\rain.run" }), "1.mp4")).toBe("asset:C:\\Dogear\\rain.run\\1.mp4");
});
