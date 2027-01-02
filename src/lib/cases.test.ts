import { describe, expect, it } from "vitest";
import { failed, passed, testCase } from "../testCases";
import { page } from "../testWiki";
import { bareOf, casesOf, fieldsOf, fitting, grouped, lastWorked, sorted, stillThere } from "./cases";
import { wordsOf } from "./caseWords";

const LAMP = testCase("lamp", { title: "The dark lamp", part: "Lamps", about: "Ana", pages: ["oil", "ana"], results: [passed("0.4.9", "3")] });
const LOAF = testCase("loaf", { title: "A loaf", type: "Interaction", part: "Shops", pages: ["bread"], results: [failed("0.4.12", "4"), passed("0.4.10", "2")] });
const WELL = testCase("well", { title: "The well", part: "Street lamp", about: "ana" });
const ALL = [LAMP, LOAF, WELL];
const PAGES = [page("oil", { title: "Lamp oil" }), page("ana"), page("bread"), page("mill"), page("shed", { archived: true })];
const fields = fieldsOf(new Map([["Lantern/oil", "Lamp oil"]]));
const field = (key: string) => fields.find((it) => it.key === key) ?? fields[0]!;
const names = (all: { name: string }[]) => all.map((it) => it.name);
const groups = (key: string) => grouped(ALL, field(key)).map((it) => [it.name, ...names(it.cases)]);

describe("the test cases' order, groups and filters", () => {
  it("groups by what each has, and the ones without it come last", () => {
    expect(groups("state")).toEqual([["Failed", "loaf"], ["Never tested", "well"], ["Passed", "lamp"]]);
    expect(groups("about")).toEqual([["Ana", "lamp", "well"], ["No person or place", "loaf"]]);
    // One that's on two pages is at both.
    expect(groups("page")).toEqual([["ana", "lamp"], ["bread", "loaf"], ["Lamp oil", "lamp"], ["No page", "well"]]);
    // 0.4.10 is newer than 0.4.9.
    expect(groups("version")).toEqual([["0.4.10", "loaf"], ["0.4.9", "lamp"], ["Never worked", "well"]]);
  });

  it("sorts by any of them, and both ways", () => {
    expect(names(sorted(ALL, { by: "title", back: false }, fields))).toEqual(["loaf", "lamp", "well"]);
    expect(names(sorted(ALL, { by: "version", back: false }, fields))).toEqual(["loaf", "lamp", "well"]);
    // What has no version stays at the end.
    expect(names(sorted(ALL, { by: "version", back: true }, fields))).toEqual(["lamp", "loaf", "well"]);
  });

  it("finds the ones with everything you look for", () => {
    expect(names(fitting(ALL, { type: ["quest"], about: ["ana"] }, fields))).toEqual(["lamp", "well"]);
    expect(names(fitting(ALL, { type: ["quest"], version: [""] }, fields))).toEqual(["well"]);
    expect(stillThere({ type: ["quest", "sound"], part: ["roof"] }, fields, ALL)).toEqual({ type: ["quest"] });
  });

  it("knows which pages have none", () => {
    expect(names(bareOf(PAGES, ALL))).toEqual(["mill"]);
    // Without any test case there's nothing to miss.
    expect(bareOf(PAGES, [])).toEqual([]);
    expect(names(casesOf({ project: "Lantern", name: "oil" }, [...ALL, { ...LAMP, name: "old", archived: true }]))).toEqual(["lamp"]);
  });

  it("says when it last worked", () => {
    expect(ALL.map(lastWorked)).toEqual(["Last worked in 0.4.9", "Last worked in 0.4.10", "Never tested"]);
    expect(lastWorked(testCase("new", { results: [failed("0.4.1", "1")] }))).toBe("Never worked yet");
  });

  it("offers the words that there are, each once", () => {
    expect(wordsOf(ALL, ["Lamps", "Bag"])).toEqual({ type: ["Quest", "Interaction"], part: ["Lamps", "Bag", "Shops", "Street lamp"], about: ["Ana"] });
  });
});
