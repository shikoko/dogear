import { expect, type Page, test } from "@playwright/test";
import type { Part, Plan } from "../src/planApi";
import { NOTE_BOX, NOTES, OVERVIEW, PLAN, step } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const part = (what: Part["what"], rest: Partial<Part>): Part => ({ what, text: "", menu: [], commands: [], new: false, need: null, ...rest });
const commit = step("Commit the new houses, with everything that belongs to them", {
  git: true,
  parts: [part("commit", { commands: ["feature/new-houses"], new: true }), part("message", { commands: ["Build the houses anew"] })],
});
const push = step("Send it to the others", { git: true, parts: [part("run", { commands: ["git push"] })] });
/** Bogdan does git, and this is Ana's side. */
const HOUSES: Plan = {
  ...structuredClone(PLAN),
  title: "New houses",
  sections: [
    { name: "Build", about: "", steps: [step("Pull and build"), commit] },
    { name: "In the square", about: "", steps: [step("Walk into each house"), push] },
  ],
  on: "pull and build",
  before: {},
  shared: true,
  forGit: [{ number: 1, name: "Bogdan" }],
  held: { number: 2, name: "Ana", mine: true, since: 0, last: 0, lost: false },
};

const title = (page: Page) => page.getByRole("main").getByRole("heading", { level: 1 });
const without = (page: Page) => page.getByRole("button", { name: "Go on without it" });
const went = async (page: Page) => (await sent(page)).filter(([it]) => it === "answer_step").length;

test("a step with git is for whoever does git, and you go on without it", async ({ page }) => {
  await page.setViewportSize({ width: 1240, height: 740 });
  await openPage(page, { label: "notebook", overview: OVERVIEW, notes: NOTES, plans: [HOUSES] });
  await page.getByRole("navigation").getByRole("button", { name: /New houses/ }).click();
  // The ones of somebody else don't count.
  await expect(page.locator(".far").first()).toHaveText("0 of 2");
  await expect(page.locator(".list .step", { hasText: "Commit the new" }).locator(".person")).toHaveText("Bogdan");
  await page.keyboard.press("ArrowRight");
  await expect(title(page)).toHaveText(/^Commit the new houses/);
  await expect(page.locator(".for-other")).toHaveText("Bogdan does this one. You can go on without it.");
  await expect(page.locator(".where small")).toHaveText("Build");
  for (const name of [/^Done/, /Something's wrong/, /^Run/]) await expect(page.locator("main.open").getByRole("button", { name })).toHaveCount(0);
  expect(await cutOff(page)).toEqual([]);
  await page.keyboard.press("w");
  await page.keyboard.press("Enter");
  await expect(title(page)).toHaveText("Walk into each house");
  await page.keyboard.press("ArrowRight");
  await expect(title(page)).toHaveText("Send it to the others");
  await expect(page.getByRole("button", { name: /^Run/ })).toHaveCount(0);
  await without(page).click();
  await expect(title(page)).toHaveText("Pull and build");
  expect(await went(page)).toBe(0);
});

test("your end comes without the steps of whoever does git", async ({ page }) => {
  await page.setViewportSize({ width: 1240, height: 740 });
  const answers = { "pull and build": { verdict: "done" as const }, "walk into each house": { verdict: "done" as const } };
  await openPage(page, { label: "notebook", overview: OVERVIEW, notes: NOTES, plans: [{ ...HOUSES, answers, on: push.key }] });
  await page.getByRole("navigation").getByRole("button", { name: /New houses/ }).click();
  await expect(page.locator(".far").first()).toHaveText("2 of 2");
  await without(page).click();
  await expect(page.locator(".plan-end")).toBeVisible();
});

test("the small box also goes on without it", async ({ page }) => {
  await page.setViewportSize({ width: 520, height: 520 });
  await openPage(page, { label: "note", noteBox: { ...NOTE_BOX, plan: { ...HOUSES, on: commit.key } } });
  await expect(page.locator(".now strong")).toHaveText("Build");
  await expect(page.locator(".now .for-other")).toHaveText("Bogdan does this one. You can go on without it.");
  await expect(page.locator(".now .part")).toHaveCount(0);
  expect(await cutOff(page)).toEqual([]);
  await expect(page.getByRole("button", { name: /Done|wrong/ })).toHaveCount(0);
  await page.keyboard.press("Enter");
  expect((await sent(page)).filter(([it]) => it === "go_to_step").at(-1)?.[1]).toMatchObject({ key: "walk into each house" });
});
