import { describe, expect, it } from "vitest";
import { noteSteps, plan, step } from "../testPlan";
import type { Answer } from "../planApi";
import { alongWith, isAgain, kindOf, left, placeOf, stateOf, stepsOf, tally } from "./plans";
import { besideIt, startOf, tickSays, toTick, toUndo, wholeKey, wrongSays } from "./shared";
import type { Listed } from "../api";

const [bench, lamp, door] = noteSteps("Walk", ["bench", "lamp", "door"]);
const walk = (answers: Record<string, Answer["verdict"]> = {}, rest = {}) =>
  plan({
    sections: [{ name: "", about: "", steps: [step("Build"), bench!, lamp!, door!, step("Look")] }],
    answers: Object.fromEntries(Object.entries(answers).map(([key, verdict]) => [key, { verdict }])),
    ...rest,
  });
const keys = (steps: { key: string }[]) => steps.map((it) => it.key);

describe("a step that checks several notes", () => {
  it("is there once, and counts once", () => {
    const it = walk();
    expect(keys(stepsOf(it))).toEqual(["Build", "Walk [bench]", "Look"]);
    expect([left(it), placeOf(it, lamp!), placeOf(it, step("Look"))]).toEqual([3, "Step 2 of 3", "Step 3 of 3"]);
    expect(["Walk [door]", "Look", "gone"].map((key) => wholeKey(it, key))).toEqual(["Walk [bench]", "Look", "gone"]);
  });

  it("is open until each note has an answer, and wrong if one of them is", () => {
    const some = walk({ "Walk [bench]": "done", "Walk [lamp]": "wrong" });
    expect([stateOf(some, bench!), left(some)]).toEqual(["open", 3]);
    const all = walk({ "Walk [bench]": "done", "Walk [lamp]": "wrong", "Walk [door]": "done" });
    expect([stateOf(all, bench!), left(all), tally(all)]).toEqual(["wrong", 2, { done: 0, wrong: 1, skipped: 0, open: 2 }]);
    expect(stateOf(walk({ "Walk [bench]": "done", "Walk [lamp]": "done", "Walk [door]": "done" }), bench!)).toBe("done");
  });

  it("has to be tested again if one of its notes has", () => {
    const again = walk({ "Walk [bench]": "done", "Walk [door]": "done" }, { before: { "Walk [lamp]": { verdict: "wrong" } } });
    expect([isAgain(again, bench!), kindOf(again, bench!), startOf(again, bench!).key]).toEqual([true, "again", "Walk [lamp]"]);
  });

  it("is ticked for every note that's left, and the tick is taken back for all of them", () => {
    const says = (it: ReturnType<typeof walk>, here = lamp!) => [keys(toTick(it, here)), tickSays(it, here, true)];
    expect(says(walk())).toEqual([["Walk [bench]", "Walk [lamp]", "Walk [door]"], "All fixed"]);
    expect(says(walk({ "Walk [bench]": "wrong" }))).toEqual([["Walk [lamp]", "Walk [door]"], "The rest is fixed"]);
    expect(says(walk({ "Walk [bench]": "wrong", "Walk [door]": "done" }))).toEqual([["Walk [lamp]"], "Fixed"]);
    const all = walk({ "Walk [bench]": "done", "Walk [lamp]": "wrong", "Walk [door]": "done" });
    expect(says(all)).toEqual([["Walk [lamp]"], "Fixed"]);
    expect([toUndo(all, lamp!), toUndo(all, door!)].map(keys)).toEqual([["Walk [lamp]"], ["Walk [bench]", "Walk [door]"]]);
  });

  it("says that only the note you're at is wrong", () => {
    expect([wrongSays(lamp!, true), wrongSays(lamp!, false)]).toEqual(["This one is still wrong", "This one is wrong"]);
    const some = walk({ "Walk [bench]": "wrong" });
    expect([tickSays(some, lamp!, true, true), wrongSays(lamp!, true, true)]).toEqual(["Rest is fixed", "This one isn't"]);
    expect([wrongSays(step("Look"), true), wrongSays(step("Look"), false)]).toEqual(["Still wrong", "Wrong"]);
  });

  it("has a note above and one below, and stops at its ends", () => {
    const it = walk();
    expect([besideIt(it, lamp!, -1)?.key, besideIt(it, lamp!, 1)?.key]).toEqual(["Walk [bench]", "Walk [door]"]);
    expect([besideIt(it, bench!, -1), besideIt(it, door!, 1)]).toEqual([undefined, undefined]);
  });

  it("gives each note that's still wrong along, by the same number", () => {
    const it = walk({ "Walk [bench]": "wrong", "Walk [door]": "wrong" });
    const notes = ["bench", "lamp", "door"].map((id) => ({ id, project: "Lantern", note: { status: "new" } }) as Listed);
    expect(alongWith(it, notes).map(({ note, step }) => [note.id, step])).toEqual([["bench", "Step 2"], ["door", "Step 2"]]);
  });
});
