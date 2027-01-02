import { expect, it, vi } from "vitest";
import type { Step } from "../planApi";
import { noteSteps, part, plan, step, ways } from "../testPlan";
import { ran, testRun } from "../testRuns";
import type { Numbered } from "./numbers";
import { allOf, byHand, doesIn, fileOf, isYours, ofRun, partedAt, partedIn, withRun } from "./testRun";
import { linesOf } from "./plans";
import type { Plan } from "../planApi";

vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset:${path}` }));

const planOf = (...steps: Step[]) => plan({ sections: [{ name: "", about: "", steps }] });
/** Before the app is open, everything is taken to be something it does. */
const all = doesIn("Lantern", []);
const given = (it: Plan) => allOf(partedIn(it, all).runs, all);
const open = { project: "Lantern", version: "", takesYouThere: true };
const BUY = step("Buy a loaf", {
  commands: ["bag clear"],
  parts: [part("run", "", ["npm run build"]), part("do", "Buy it", ["shop buy bread"]), part("there", "", ["go bakery"]), part("do", "Talk to Ana"), part("check", "1", ["bag count bread"]), part("see", "Ana waves")],
});

it("gives the app its commands and places in order, and none for a terminal", () => {
  const lamps = planOf(BUY, step("Look up", { parts: [part("run", "", ["git pull"]), part("see", "Clouds")] }));
  expect(given(lamps)).toEqual(["bag clear", "shop buy bread", "go bakery", "bag count bread"]);
  expect(partedIn(lamps, all).yours.map((it) => it.key)).toEqual(["Look up"]);
  expect(byHand(BUY, all)).toEqual(["`npm run build`", "Talk to Ana"]);
});

it("doesn't leave out what a place does", () => {
  const parts = [part("do", "Go to the harbour"), part("there", "", ["go harbour"]), part("do", "Look around"), part("do", "Make it night", ["day 22:00"]), part("there", "", ["go bakery"]), part("do", "Build it"), part("run", "", ["npm run build"])];
  expect(byHand(step("Walk", { parts }), all)).toEqual(["Look around", "Build it (`npm run build`)"]);
});

it("leaves out what the app doesn't run, as soon as it's open", () => {
  const parts = [part("do", "Go to the harbour"), part("there", "", ["go 1 2 3"]), part("do", "Turn on the numbers", ["fps on"]), part("do", "Make it rain", ["Weather rain"]), part("do", "Turn them off", ["fps on"]), part("see", "Rain"), part("check", "10", ["lamps lit"])];
  const rain = step("Rain", { commands: ["bag clear"], parts });
  const numbers = step("Numbers", { parts: [part("do", "Turn on the numbers", ["fps on"])] });
  const does = doesIn("Lantern", [{ ...open, runsCommands: ["weather"] }]);
  expect(partedAt(rain, does)).toEqual({ does: [{ command: "go 1 2 3", place: true }, { command: "Weather rain", place: false }], left: ["bag clear", "fps on", "lamps lit"] });
  expect(byHand(rain, does)).toEqual(["`bag clear`", "Turn on the numbers (`fps on`)", "Turn them off (`fps on`)", "`lamps lit`"]);
  expect(linesOf(rain).map((line) => isYours(line, does))).toEqual([false, true, false, true, false, true]);
  const { runs, whole, half, yours } = partedIn(planOf(rain, numbers), does);
  expect([runs, whole, half, yours]).toEqual([[rain], [], [rain], [numbers]]);
  // An app that only runs commands can't take you to a spot.
  expect(byHand(rain, doesIn("Lantern", [{ ...open, takesYouThere: false, runsCommands: ["weather"] }]))).toContain("Go to the harbour");
  // Another project's app says nothing about this one.
  expect(partedAt(numbers, doesIn("Lantern", [{ ...open, project: "Town" }])).left).toEqual([]);
});

it("says what a run did, what it left to you, and what you didn't choose for it", () => {
  const [buy, rain, look] = [BUY, step("Rain", { commands: ["weather rain"] }), step("Look up")];
  const its = planOf(buy, rain, look);
  const keys = (of: ReturnType<typeof ofRun>) => [of.does, of.shown, of.later, of.yours].map((steps) => steps.map((it) => it.key));
  expect(keys(ofRun(its, testRun([ran("Rain")])))).toEqual([["Buy a loaf", "Rain"], ["Buy a loaf", "Rain"], [], ["Look up"]]);
  // The app ran nothing of it.
  expect(keys(ofRun(its, testRun([ran("Rain")], { of: ["Rain"] })))).toEqual([["Rain"], ["Rain"], [], ["Buy a loaf", "Look up"]]);
  expect(keys(ofRun(its, testRun([ran("Rain")], { of: ["Rain"], part: true })))).toEqual([["Rain"], ["Rain"], ["Buy a loaf"], []]);
  expect(keys(ofRun(its, testRun([ran("Rain"), ran("Buy a loaf")], { of: ["Rain"], part: true })))).toEqual([["Rain"], ["Buy a loaf", "Rain"], [], []]);
});

it("does a step for several notes once, and leaves out what depends on an answer", () => {
  const twice = noteSteps("Walk", ["bench", "lamp"], { commands: ["go square"] });
  const asking = ways().map((it) => ({ ...it, commands: [it.key] }));
  expect(given(planOf(...twice, ...asking))).toEqual(["go square", "Build it", "Walk in the rain"]);
});

it("says at each number what came of it, and what you checked yourself counts first", () => {
  const number = (text: string, rest: Partial<Numbered> = {}): Numbered => ({ text, runs: true, ...rest });
  const numbers = [number("bag clear"), number("bag clear"), number("coins", { check: { should: "16" } })];
  const commands = [{ command: "bag clear", refused: "It's full" }, { command: "bag clear" }, { command: "coins", should: "16", said: "12", right: false }];
  const [first, second, coins] = withRun(numbers, ran("buy", { commands }));
  expect([first?.ran?.refused, second?.ran?.refused, coins?.check?.kept?.said]).toEqual(["It's full", undefined, "12"]);
  const kept = { command: "coins", should: "16", said: "16", right: true };
  expect(withRun([number("coins", { check: { should: "16", kept } })], ran("buy", { commands }))[0]?.check?.kept).toBe(kept);
  expect(withRun(numbers, undefined)).toEqual(numbers);
});

it("finds its files in the run's folder", () => {
  expect(fileOf(testRun([], { folder: "C:\\Dogear\\rain.run" }), "1.mp4")).toBe("asset:C:\\Dogear\\rain.run\\1.mp4");
});

it("repeats, waits for a yes and writes down, and leaves that to you if the app doesn't run it", () => {
  const bell = step("Ring", { parts: [{ ...part("repeat", "", ["bell ring"]), times: 5 }, { ...part("until", "", ["door is open"]), seconds: 90 }, part("write", "", ["bell count"])] });
  expect(partedAt(bell, all).does).toEqual([
    { command: "bell ring", place: false, times: 5 },
    { command: "door is open", place: false, until: 90 },
    { command: "bell count", place: false, written: true },
  ]);
  expect(given(planOf(bell))).toEqual(["bell ring (5 times)", "door is open", "bell count"]);
  expect(byHand(bell, doesIn("Lantern", [{ ...open, runsCommands: ["weather"] }]))).toEqual(["Do it several times (`bell ring`)", "Wait until it says yes (`door is open`)", "Write down what it says (`bell count`)"]);
  const checks: Numbered[] = [{ text: "door is open", runs: true, check: { should: "yes" } }, { text: "bell count", runs: true, check: { should: "" } }];
  const done = withRun(checks, ran("Ring", { commands: [{ command: "door is open", said: "yes", waited: 12 }, { command: "bell count", said: "5", written: true }] }));
  expect(done.map((it) => it.check?.kept?.said)).toEqual(["yes", "5"]);
});
