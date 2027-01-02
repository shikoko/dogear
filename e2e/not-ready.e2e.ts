import { expect, type Page, test } from "@playwright/test";
import { openPlan, top } from "./going";
import { NOTE_BOX, NOTES, OVERVIEW, PLAN } from "./made-up";
import { cutOff, openPage } from "./stand-in";

const why = "a fix for the lamps is being merged";
/** As long as a reason can be. */
const long = "the lamps are being built again with the new glass, and after that the harbour has to be lit from the sea, so there's nothing to look at until both of them are merged and the game has been built once more";
const waiting = { ...PLAN, title: "The sea at night", notReady: why, before: {} };
const next = { ...PLAN, name: "rain", title: "Rainy evenings" };

const box = async (page: Page, plan: typeof waiting) => {
  await page.setViewportSize({ width: 520, height: 520 });
  await openPage(page, { label: "note", noteBox: { ...NOTE_BOX, plan, project: "Lantern" }, plans: [plan] });
};

test("a plan that isn't ready says why instead of its steps", async ({ page }) => {
  await page.setViewportSize({ width: 1100, height: 740 });
  await openPage(page, { label: "notebook", overview: OVERVIEW, notes: NOTES, plans: [waiting, next] });
  await openPlan(page, /^The sea at night/);
  const main = page.getByRole("main");
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("This plan isn't ready yet");
  await expect(main).toContainText("A fix for the lamps is being merged");
  await expect(main).not.toContainText(PLAN.sections[0]!.steps[0]!.text);
  expect(await cutOff(page)).toEqual([]);
  await page.keyboard.press("Enter");
  await expect(top(page).locator("h1, b").first()).toHaveText("Rainy evenings");
});

test("a long reason stands beside the picture in the small box", async ({ page }) => {
  await box(page, { ...waiting, notReady: long });
  await expect(page.locator(".what")).toContainText("built once more");
  const { words, sign } = await page.evaluate(() => {
    const range = document.createRange();
    range.selectNodeContents(document.querySelector(".what small")!);
    const right = Math.max(...[...range.getClientRects()].map((it) => it.right));
    return { words: right, sign: document.querySelector(".sign")!.getBoundingClientRect().left };
  });
  expect(words).toBeLessThan(sign);
  expect(await page.locator(".what").evaluate((it) => it.scrollHeight - it.clientHeight)).toBe(0);
  expect(await cutOff(page)).toEqual([]);
});

test("Home has a plan that isn't ready, and a long reason fits on its page", async ({ page }) => {
  await page.setViewportSize({ width: 1100, height: 740 });
  await openPage(page, { label: "notebook", overview: OVERVIEW, notes: NOTES, plans: [{ ...waiting, notReady: long }] });
  expect(await cutOff(page)).toEqual([]);
  await page.getByRole("button", { name: "Not ready yet The sea at night" }).click();
  await expect(page.getByRole("main")).toContainText("built once more");
  expect(await cutOff(page)).toEqual([]);
});
