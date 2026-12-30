import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Listed } from "../api";
import { part, plan, step } from "../testPlan";
import {
  alongWith, canTest, commandsOf, copyResults, inParts, isAt, isWaiting, keyAt, kindOf, left, linesOf, nameOf, nextPart, notedAt, onlyWait, placeOf, SAID, saidIn, stepsOf, tally, titleOf, whyWrong, wordsOf,
} from "./plans";

const api = vi.hoisted(() => ({ planResults: vi.fn(), toldResults: vi.fn() }));
vi.mock("../planApi", () => api);
const copyText = vi.hoisted(() => vi.fn());
vi.mock("./clipboard", () => ({ copyText }));

const done = { verdict: "done" } as const;

describe("a plan", () => {
  it("counts what's done, wrong and left", () => {
    const some = plan({ answers: { "Build it": done, "Tell Claude": done, "The bench": { verdict: "wrong" } } });
    expect(tally(some)).toEqual({ done: 2, wrong: 1, skipped: 0, open: 2 });
    expect(left(some)).toBe(2);
    // An answer to a step that's no longer in the plan doesn't count.
    expect(left(plan({ answers: { "An old step": done } }))).toBe(5);
  });

  it("numbers its steps, and its questions apart", () => {
    const it = plan();
    expect(placeOf(it, step("Walk in the rain"))).toBe("Step 3 of 5");
    expect(placeOf(it, step("Is it too dark?", { kind: "ask" }))).toBe("Question 1 of 1");
  });

  it("goes on with the next number that isn't over, and then with one before it", () => {
    const part = (number: number, name = `${number}`, rest = {}) => plan({ name, part: { number, of: null }, ...rest });
    const [one, old, two, three] = [part(1), part(1, "old"), part(2, "2", { ended: true }), part(3)];
    const all = [plan(), one, old, two, three];
    expect(all.map((it) => nextPart(it, all)?.name)).toEqual([undefined, "3", "3", "3", "1"]);
    expect(nextPart(one, [plan(), one])).toBeUndefined();
  });

  it("waits while it isn't ready, if there's something left in it", () => {
    const part = (number: number, rest = {}) => plan({ name: `${number}`, part: { number, of: null }, ...rest });
    const notReady = "a fix is being merged";
    const [one, two, three] = [part(1), part(2, { notReady }), part(3)];
    expect([one, two, three].map((it) => [isWaiting(it), canTest(it)])).toEqual([[false, true], [true, false], [false, true]]);
    expect(nextPart(one, [one, two, three])?.name).toBe("3");
    const answers = Object.fromEntries(stepsOf(two).map((it) => [it.key, done]));
    const over = [{ ...two, ended: true }, { ...two, answers }, { ...two, sections: [], unreadable: "There are no steps in this plan." }];
    expect(over.map(isWaiting)).toEqual([false, false, false]);
  });

  it("is called after its title, its branch or its file", () => {
    expect(nameOf(plan())).toBe("Rainy evenings");
    expect(nameOf(plan({ title: "" }))).toBe("feature/rain");
    expect(nameOf(plan({ branch: "", title: "" }))).toBe("rainy-evenings");
  });

  it("knows a note from a step that has another key now", () => {
    const lamps = step("lamps", { was: ["the lamps come on"] });
    const at = (key?: string) => isAt(lamps, { note: { step: key } } as Listed);
    expect([at("lamps"), at("the lamps come on"), at("look"), at()]).toEqual([true, true, false, false]);
  });

  it("says where a step stands, and what it's about", () => {
    const again = plan({ before: { "Walk in the rain": { verdict: "wrong" } }, answers: { "Build it": done } });
    expect(stepsOf(again).map((it) => SAID[kindOf(again, it)])).toEqual(["Done", "Stop", "Test again", "", "Question"]);
    expect(wordsOf(step("Open `Levels`"))).toBe("Open Levels");
    expect(wordsOf(step("", { commands: ["go", "stay"] }))).toBe("go, stay");
  });

  it("still has the start of what you said in a note that's deleted", () => {
    expect(saidIn("2026-12-24 184210 too-dark-here")).toBe("Too dark here");
    expect(saidIn("2026-12-24 184210 the-bench-is-blocking-the-door 2")).toBe("The bench is blocking the door…");
    expect(["2026-12-24 184210", "bench"].map(saidIn)).toEqual(["2026-12-24 184210", "bench"]);
  });

  it("has a key for each command, in the order they're needed", () => {
    const go = part("do", "Go", ["go", "run"]);
    const look = part("do", "Look", ["look"]);
    const parts = [go, part("see", "a cat"), part("see", "a dog"), look, part("wait", "a minute"), part("see", "both")];
    const walk = step("Walk", { commands: ["start"], parts });
    expect(commandsOf(walk)).toEqual(["start", "go", "run", "look"]);
    expect([go, look].map((it) => keyAt(walk, it))).toEqual([2, 4]);
    expect(linesOf(walk).map((line) => line.map((it) => it.text))).toEqual([["Go"], ["a cat", "a dog"], ["Look"], ["a minute"], ["both"]]);
    expect(onlyWait(walk)?.text).toBe("a minute");
    expect(onlyWait(step("Wait", { parts: [part("wait", "a"), part("wait", "b")] }))).toBeUndefined();
  });

  it("calls a step by its title, if it has one", () => {
    expect([titleOf(step("Walk")), titleOf(step("Run A > B", { title: "Run B" }))]).toEqual(["Walk", "Run B"]);
  });

  it("has commands in the middle of its words", () => {
    expect(inParts("Type `weather rain` twice")).toEqual([
      { words: "Type ", code: false },
      { words: "weather rain", code: true },
      { words: " twice", code: false },
    ]);
    expect(inParts("It's 5` long")).toEqual([{ words: "It's 5` long", code: false }]);
  });
});

describe("the notes made at a step", () => {
  const made = (id: string, rest: Partial<Listed["note"]> = {}) => ({ id, project: "Lantern", note: { plan: "rain", step: "The bench", status: "new", ...rest } }) as Listed;
  const [one, two] = [made("one"), made("two", { status: "claude" })];
  const bench = step("The bench", { note: "one" });
  const wrong = { "The bench": { verdict: "wrong" } } as const;
  const noted = { "The bench": ["one", "two"] };

  it("say why it's wrong, until there's a fix to look at", () => {
    const it = plan({ name: "rain", noted, answers: wrong });
    expect(notedAt(it, bench, [two, one])).toEqual([one, two]);
    expect(whyWrong(it, bench, [two, one])).toEqual([one, two]);
    const fixed = made("one", { status: "check" });
    expect(notedAt(it, bench, [two, fixed])).toEqual([two]);
    expect(whyWrong(it, bench, [two, fixed])).toEqual([fixed]);
    // A note that the plan names isn't one of them.
    expect(whyWrong(plan({ noted: { "The bench": ["two"] }, answers: wrong }), bench, [two, one])).toEqual([one]);
  });

  it("go along with the results, and so does one about something else", () => {
    const it = plan({ name: "rain", noted, answers: wrong });
    const along = alongWith(it, [made("cat", { step: "" }), two, made("old", { status: "check" }), one]);
    expect(along.map(({ note, step }) => [note.id, step])).toEqual([["cat", "Not about a step"], ["two", "Step 4"], ["one", "Step 4"]]);
  });
});

describe("copying the results", () => {
  beforeEach(() => {
    api.planResults.mockReset().mockResolvedValue({ text: "How it went", notes: ["7"] });
    api.toldResults.mockReset().mockResolvedValue(undefined);
    copyText.mockReset().mockResolvedValue(undefined);
  });

  it("writes down that Claude has them", async () => {
    await copyResults(plan());
    expect(copyText).toHaveBeenCalledWith("How it went");
    expect(api.toldResults).toHaveBeenCalledWith(plan(), ["7"]);
  });

  it("doesn't write it down if they couldn't be copied", async () => {
    copyText.mockRejectedValue("No clipboard");
    await expect(copyResults(plan())).rejects.toBe("No clipboard");
    expect(api.toldResults).not.toHaveBeenCalled();
  });
});
