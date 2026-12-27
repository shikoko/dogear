import { expect, it } from "vitest";
import type { Listed } from "../api";
import { plan } from "../testPlan";
import { lentTo } from "./lent";

const note = (id: string, rest: Partial<Listed["note"]> = {}, project = "Lantern") =>
  ({ project, id, folder: id, unreadable: "", note: { picture: "picture.png", ...rest } }) as unknown as Listed;
const NOTES = Array.from({ length: 40 }, (_, at) => note(`2026-12-24 1842${10 + at} the-bench`));
const PLANS = Array.from({ length: 30 }, (_, at) => plan({ name: `${at + 1}-harbour` }));

const lent = (notes: Listed[], plans = PLANS) => plans.map((it) => lentTo(it, plans.filter((other) => other !== it), notes)?.id);

it("gives each plan another picture, and the same one each time", () => {
  const first = lent(NOTES);
  expect(new Set(first).size).toBe(30);
  expect(lent([...NOTES].reverse(), [...PLANS].reverse()).reverse()).toEqual(first);
});

it("mostly keeps them when there's a new note", () => {
  const before = lent(NOTES);
  const after = lent([...NOTES, note("2026-12-25 101500 the-lamp")]);
  expect(before.filter((it, at) => it !== after[at]).length).toBeLessThan(10);
});

it("starts again when there are more plans than pictures", () => {
  const all = lent(NOTES.slice(0, 10));
  expect(all).not.toContain(undefined);
  expect(new Set(all).size).toBe(10);
});

it("only takes pictures of the plan's own project", () => {
  const others = [note("a", { picture: "" }), note("b", {}, "Paintbox"), { ...note("c"), unreadable: "It's broken" }];
  expect(lentTo(plan(), [], others)).toBeUndefined();
  expect(lentTo(plan(), [], [...others, note("d")])?.id).toBe("d");
});
