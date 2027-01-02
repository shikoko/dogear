import { describe, expect, it } from "vitest";
import type { Plan } from "../planApi";
import { plan, step } from "../testPlan";
import { nextPart } from "./plans";
import { doneIn, inRounds, isRound, lightsOf, nextIn, placeIn, replacing, roundOf, stepsIn } from "./rounds";

const all = 12;
const inRound = (number: number, rest: Partial<Plan> = {}): Plan =>
  plan({
    name: `plan-${number}`,
    title: `Plan ${number}`,
    round: "The big build",
    part: { number, of: null },
    sections: [{ name: "", about: "", steps: [step("Look"), step("Listen")] }],
    begun: false,
    ...rest,
  });
const done = { Look: { verdict: "done" }, Listen: { verdict: "wrong" } } as const;
const told = { Look: { verdict: "done", told: true }, Listen: { verdict: "wrong", told: true } } as const;
const names = (plans: Plan[]) => plans.map((it) => it.name);

describe("a round", () => {
  it("has the plans that name it, however it's written, in one project", () => {
    const plans = [
      inRound(1),
      inRound(2, { round: "the big build" }),
      inRound(3, { round: "The next build" }),
      inRound(4, { project: "Garden" }),
      plan(),
    ];
    const round = roundOf(plans[0], plans)!;
    expect(round.name).toBe("The big build");
    expect(names(round.plans)).toEqual(["plan-1", "plan-2"]);
    expect(roundOf(plans[4], plans)).toBeUndefined();
    expect(roundOf(undefined, plans)).toBeUndefined();
  });

  it("is listed once, where its first plan is", () => {
    const plans = [plan({ name: "before" }), inRound(1), plan({ name: "between" }), inRound(2)];
    expect(inRounds(plans).map((it) => (isRound(it) ? names(it.plans) : it.name))).toEqual(["before", ["plan-1", "plan-2"], "between"]);
  });

  it("has a light for each plan, or for a few together if there are too many", () => {
    // The last 23 are done, and you're in the first.
    const plans = Array.from({ length: 115 }, (_, at) => inRound(at + 1, at > 91 ? { answers: told } : {}));
    const few = roundOf(plans[0], [plans[0]!, plans[1]!, plans[114]!])!;
    expect(lightsOf(few, 20)).toEqual(["now", "open", "done"]);
    const lights = lightsOf(roundOf(plans[0], plans)!, 20);
    expect(lights).toEqual(["now", ...Array<string>(15).fill("open"), ...Array<string>(4).fill("done")]);
  });

  it("knows how far you are", () => {
    const plans = Array.from({ length: all }, (_, at) => inRound(at + 1));
    plans[0] = inRound(1, { answers: done });
    plans[1] = inRound(2, { ended: true });
    plans[2] = inRound(3, { answers: { Look: { verdict: "done" } } });
    const round = roundOf(plans[2], plans)!;
    expect(doneIn(round)).toBe(2);
    expect(stepsIn(round)).toEqual({ done: 3, all: 24 });
    expect(placeIn(round, plans[2])).toBe("3 of 12 in The big build");
  });

  it("goes on with what you started, then the first one left, then results that Claude doesn't have", () => {
    const next = (...plans: Plan[]) => nextIn(roundOf(plans[0], plans)!)?.name;
    expect(next(inRound(1), inRound(2, { begun: true }))).toBe("plan-2");
    expect(next(inRound(1, { answers: done }), inRound(2), inRound(3))).toBe("plan-2");
    expect(next(inRound(1, { answers: told }), inRound(2, { answers: done }))).toBe("plan-2");
    expect(next(inRound(1, { answers: told }), inRound(2, { answers: told }))).toBeUndefined();
  });

  it("replaces a plan as a whole, also if one of its plans is replaced again", () => {
    const old = plan({ name: "old", archived: true, newer: ["plan-1", "gone", "well"] });
    const [first, second] = [inRound(1, { archived: true, newer: ["plan-2"] }), inRound(2)];
    const plans = [old, first, second, inRound(3), plan({ name: "well" }), plan({ name: "plan-2", project: "Garden" })];
    expect(replacing(old, plans).map((it) => (isRound(it) ? names(it.plans) : it.name))).toEqual([["plan-2", "plan-3"], "well"]);
    expect(replacing(old, [old])).toEqual([]);
  });

  it("is what a plan goes on in, and not another round or a plan with a number", () => {
    const [first, second] = [inRound(1), inRound(2)];
    const others = [plan({ name: "numbered", title: "Rain, part 2 of 2", part: { number: 2, of: 2 } }), inRound(2, { name: "other", round: "Another" })];
    expect(nextPart(first, [...others, first, second])?.name).toBe("plan-2");
    expect(nextPart(second, [...others, second])).toBeUndefined();
  });
});
