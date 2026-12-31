import { describe, expect, it } from "vitest";
import type { Listed, Status } from "../api";
import { part, plan, step } from "../testPlan";
import { action, page, section } from "../testWiki";
import { byKind, find, linksTo, markOf, nearFirst, notesOf, placeOf, textOf } from "./wiki";
import { howItWent, plansOf } from "./wikiPlans";

const oil = page("lamp-oil", { title: "Lamp oil", kind: "Things to make", where: "Mill, Harbour", about: "Pressed from **sunflower** seeds.", links: ["ana"] });
const mill = page("mill", { title: "The mill", kind: "places", about: "Ana presses oil here, on every day that isn't a Sunday, and she likes company." });
const well = page("well", { title: "Oil well", kind: "Places" });
const ana = page("ana", { title: "Ana", kind: "" });
const all = [ana, oil, well, mill];

describe("the pages of a wiki", () => {
  it("are grouped by kind, whatever its capitals, with the ones without a kind at the end", () => {
    expect(byKind(all).map((it) => [it.name, it.pages.length])).toEqual([
      ["Places", 2],
      ["Things to make", 1],
      ["Everything else", 1],
    ]);
  });

  it("are found by their titles first, and by all of the words", () => {
    expect(find(all, "oil").map((it) => it.page.name)).toEqual(["well", "lamp-oil", "mill"]);
    expect(find(all, "OIL sunflower").map((it) => it.page.name)).toEqual(["lamp-oil"]);
    expect(find(all, "submarine")).toEqual([]);
    expect(find([mill], "company")[0]?.around).toEqual({ before: "…a Sunday, and she likes ", words: "company", after: "." });
  });

  it("have the text of their steps and buttons to look in, and no commands", () => {
    const steps = [{ name: "By day", about: "", steps: [step("Fill a sack", { parts: [part("see", "It gets full"), part("there", "", ["go mill sack"])] })] }];
    const it = page("x", { sections: [section("How it goes", { what: "steps", steps }), section("Quick actions", { what: "actions", actions: [action("Give me a sack", ["sack give"])] })] });
    expect(textOf(it)).toEqual(["By day", "Fill a sack", "It gets full", "Give me a sack"]);
  });

  it("come first where you are in the app", () => {
    expect(nearFirst(all, " harbour").map((it) => it.name)).toEqual(["harbour", "Places", "Everything else"]);
    expect(nearFirst(all, "Cave").map((it) => it.name)).toEqual(byKind(all).map((it) => it.name));
  });

  it("say what links to them, whether they're news, and where they are", () => {
    expect(linksTo(ana, all)).toEqual([oil]);
    expect([page("a", { isNew: true }), page("a", { news: [{ words: "Cheaper", at: "1" }] }), ana].map(markOf)).toEqual(["New", "Changed", ""]);
    const goes = page("x", { sections: [section("Quick actions", { what: "actions", actions: [action("Fill", ["fill it"]), action("Go", ["go mill", "go well"])] })] });
    expect([placeOf(goes)?.command, placeOf(ana)]).toEqual(["go mill", undefined]);
  });

  it("have their notes and their test plans", () => {
    const note = (id: string, status: Status, at = "mill") => ({ project: "Lantern", id, note: { text: id, status, page: at } }) as Listed;
    const { todo, check, fixed } = notesOf(mill, [note("a", "new"), note("b", "claude"), note("c", "check"), note("d", "fixed"), note("e", "new", "well")]);
    expect([todo, check, fixed].map((its) => its.map((it) => it.id))).toEqual([["a", "b"], ["c"], ["d"]]);
    const steps = [{ name: "", about: "", steps: [step("One"), step("Two", { page: "well" })] }];
    const [old, now] = [plan({ name: "old", at: "2026-01-01", page: "mill", version: "0.1", sections: steps, answers: { One: { verdict: "wrong", text: "Dark" } } }), plan({ name: "now", at: "2026-02-01", page: "mill", version: "0.2", sections: steps })];
    expect(plansOf(mill, [old, now]).map((it) => it.name)).toEqual(["now", "old"]);
    expect(plansOf(well, [old]).length + plansOf(ana, [old]).length).toBe(1);
    expect(howItWent(now, mill, [])).toEqual({ says: "0.2, Not tested yet", state: "open", wrong: [] });
    expect(howItWent(old, mill, [])).toMatchObject({ state: "wrong", wrong: [{ step: "One", why: "Dark" }] });
  });
});
