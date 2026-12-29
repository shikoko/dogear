import { expect, it } from "vitest";
import type { Answer, Each, Other, Plan } from "../planApi";
import { plan } from "../testPlan";
import { howFarIs, othersAt, othersLeft, toChoose } from "./each";
import { testersOf } from "./people";
import { canEnd, canTest, isApart, isFinished, isGoing, isTold, stepsOf, waitsForOthers } from "./plans";
import { isDone, nextIn, type Round } from "./rounds";

const keys = stepsOf(plan()).map((it) => it.key);
const said = (by: number, told: boolean): Record<string, Answer> => Object.fromEntries(keys.map((key) => [key, { verdict: "done" as const, by, told }]));
const other = (rest: Partial<Other> = {}): Other => ({ number: 2, name: "Ana", answers: {}, left: keys.length, of: keys.length, asked: true, ...rest });
const forAll = (each: Partial<Each>, rest: Partial<Plan> = {}) =>
  plan({ testers: { who: "everyone" }, each: { others: [other()], asked: true, apart: [], chosen: {}, ...each }, ...rest });

const anaIsDone = other({ answers: said(2, true), left: 0 });
const youAreDone = { answers: said(1, true) };

it("goes on until everyone who tests it is done", () => {
  const yours = forAll({}, youAreDone);
  expect([waitsForOthers(yours), isFinished(yours), isDone(yours), canTest(yours), isTold(yours)]).toEqual([true, false, false, false, false]);
  const both = forAll({ others: [anaIsDone] }, youAreDone);
  expect([waitsForOthers(both), isFinished(both), isDone(both), isTold(both), isGoing(both)]).toEqual([false, true, true, true, false]);
  // Ana is done, and you haven't begun.
  expect(canTest(forAll({ others: [anaIsDone] }))).toBe(true);
});

it("doesn't wait for somebody who came later", () => {
  const tom = other({ number: 3, name: "Tom", asked: false });
  expect(othersLeft(forAll({ others: [anaIsDone, tom] }))).toEqual([]);
  expect(isFinished(forAll({ others: [anaIsDone, tom] }, youAreDone))).toBe(true);
  // Nor for you, if it's you who came later.
  expect(isFinished(forAll({ others: [anaIsDone], asked: false }))).toBe(true);
});

it("is there to choose in once everyone is done", () => {
  const apart = { apart: [keys[0]], others: [anaIsDone] };
  const open = forAll(apart, youAreDone);
  expect([isApart(open), toChoose(open), isFinished(open), canTest(open)]).toEqual([true, [keys[0]], false, true]);
  const chosen = forAll({ ...apart, chosen: { [keys[0]]: { person: 2, by: 1, at: "" } } }, youAreDone);
  expect([toChoose(chosen), isFinished(chosen), canTest(chosen)]).toEqual([[], true, false]);
  // Not while somebody still has steps left.
  expect(isApart(forAll({ ...apart, others: [anaIsDone, other({ number: 3 })] }, youAreDone))).toBe(false);
});

it("is for Claude until it has heard what everyone said", () => {
  const heardYours = forAll({ others: [other({ answers: said(2, false), left: 0 })] }, youAreDone);
  expect([isTold(heardYours), canEnd(heardYours)]).toEqual([false, true]);
});

it("goes on with another plan of the round while the others are at this one", () => {
  const next = plan({ name: "the-old-well" });
  const round = { plans: [forAll({}, { ...youAreDone, begun: true }), next] } as Round;
  expect(nextIn(round)).toBe(next);
});

it("counts everyone's answers, and says how far they are", () => {
  const both = forAll({ others: [anaIsDone] }, { answers: { [keys[0]]: { verdict: "done", by: 1 } } });
  expect(testersOf(both)).toEqual([2, 1]);
  expect(othersAt(both, keys[0])).toEqual([anaIsDone.answers[keys[0]]]);
  expect([other(), other({ left: 1 }), other({ left: 2 }), anaIsDone].map(howFarIs)).toEqual([
    "hasn't started",
    "has 1 step left",
    "has 2 steps left",
    "is done",
  ]);
});
