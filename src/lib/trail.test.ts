import { act, renderHook } from "@testing-library/react";
import { expect, it } from "vitest";
import type { Listed } from "../api";
import { testCase } from "../testCases";
import { plan } from "../testPlan";
import { page } from "../testWiki";
import { usePlaces } from "../usePlaces";
import { keyOf as caseKey } from "./cases";
import { keyOf as noteKey } from "./notes";
import { keyOf as planKey } from "./plans";
import { inRounds, type Round } from "./rounds";
import { calledNow, type Everything } from "./trail";
import { keyOf as pageKey } from "./wiki";

const NOTE = { project: "Lantern", id: "1", note: { text: "Too dark", status: "check" } } as unknown as Listed;
const RAIN = plan({ title: "Rain at `night`", round: "The big build" });
const ALL: Everything = { notes: [NOTE], plans: [RAIN], films: [], pages: [page("mill", { title: "The mill" })], cases: [testCase("lamp", { title: "The lamp" })], checked: false };

it("calls what's open by its name, and leaves out what's gone", () => {
  const called = (everything: Everything) =>
    [
      { is: "note", key: noteKey(NOTE) } as const,
      { is: "plan", key: planKey(RAIN) } as const,
      { is: "round", key: (inRounds([RAIN])[0] as Round).key } as const,
      { is: "page", key: pageKey(ALL.pages[0]!) } as const,
      { is: "case", key: caseKey(ALL.cases[0]!) } as const,
      { is: "add" } as const,
    ].map((spot) => calledNow(spot, everything));
  expect(called(ALL)).toEqual(["Too dark", "Rain at night", "The big build", "The mill", "The lamp", "Add a plan"]);
  expect(called({ notes: [], plans: [], films: [], pages: [], cases: [], checked: false })).toEqual([undefined, undefined, undefined, undefined, undefined, "Add a plan"]);
});

it("keeps the round of checking open while a note is left, or its answers show", () => {
  const at = { is: "note", key: "", among: "check" } as const;
  expect(calledNow(at, ALL)).toBe("Check this");
  expect(calledNow(at, { ...ALL, notes: [] })).toBeUndefined();
  expect(calledNow(at, { ...ALL, notes: [], checked: true })).toBe("Check this");
});

it("goes back one at a time, and starts again from a place", () => {
  const { result } = renderHook(usePlaces);
  const keys = () => [result.current.start, ...result.current.opened.map((it) => ("key" in it ? it.key : it.is))];
  act(() => result.current.go("plans", { is: "round", key: "big" }, { is: "plan", key: "rain" }));
  act(() => result.current.open({ is: "note", key: "1" }));
  // The same one again isn't another step.
  act(() => result.current.open({ is: "note", key: "1" }));
  expect(keys()).toEqual(["plans", "big", "rain", "1"]);
  act(() => result.current.swap({ is: "note", key: "2" }));
  expect(keys()).toEqual(["plans", "big", "rain", "2"]);
  act(() => result.current.back(2));
  expect(keys()).toEqual(["plans", "big", "rain"]);
  act(() => result.current.go("wiki"));
  expect(keys()).toEqual(["wiki"]);
});
