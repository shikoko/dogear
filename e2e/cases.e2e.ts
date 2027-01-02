import { expect, type Page, test } from "@playwright/test";
import { failed, passed, testCase } from "../src/testCases";
import { part } from "../src/testPlan";
import { page as pageOf } from "../src/testWiki";
import { goTo } from "./going";
import { underLights } from "./lights";
import { NOTE_BOX, NOTES, OVERVIEW, PLAN, step } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const LONG = "The Donaudampfschifffahrtsgesellschaftskapitän buys bread at night, and pays for all of it with the coins from the well";
const buy = step("Buy a loaf in the morning", { parts: [part("there", "", ["go bakery"]), part("do", "Make it morning", ["day 09:00"]), part("check", "3", ["bag count bread"]), part("see", "The baker nods")] });
const LOAF = testCase("loaf", { title: "Buy a loaf", type: "Interaction", part: "Shops", about: "The baker", pages: ["ana"], steps: [buy], results: [failed("0.5.1", "2026-12-23T10:00:00Z", { notes: [NOTES[0]!.id] }), passed("0.5.0", "2026-12-20T10:00:00Z")] });
const CAPTAIN = testCase("captain", { title: LONG, part: "The square with the fountain", about: "Donaudampfschifffahrtskapitän", state: "again", why: LONG, marked: true, results: [passed("0.5.283.1204", "2026-12-20T10:00:00Z")] });
/** As many as a large game has. */
const MANY = Array.from({ length: 300 }, (_, at) => testCase(`case-${at}`, { title: `Quest number ${at}`, part: `Part ${at % 9}`, about: `Person ${at % 40}` }));
const running = [{ project: "Lantern", version: "0.5.2", takesYouThere: true, runsCommands: ["go", "day", "bag"] }];

const book = () => ({
  label: "notebook" as const,
  overview: { ...OVERVIEW, running },
  notes: structuredClone(NOTES),
  plans: [{ ...PLAN, project: "Lantern" }],
  wiki: [pageOf("ana", { title: "Ana" }), pageOf("mill", { title: "The mill" })],
  cases: structuredClone([LOAF, CAPTAIN, ...MANY]),
  says: { "bag count bread": "2" },
});
const last = async (page: Page, name: string) => (await sent(page)).filter(([command]) => command === name).at(-1)?.[1];
const row = (page: Page, name: RegExp) => page.locator(".case-table").getByRole("button", { name });

for (const width of [900, 1100, 1240]) {
  test(`the test cases fit in a window ${width} wide`, async ({ page }) => {
    await page.setViewportSize({ width, height: 700 });
    await openPage(page, book());
    await goTo(page, "Test cases");
    await page.evaluate(() => document.fonts.ready);
    expect(await cutOff(page)).toEqual([]);
    // The part of the row that's for the title stays wide enough to read it.
    expect((await row(page, /^Buy a loaf/).boundingBox())!.width).toBeGreaterThan(200);
    await page.getByRole("button", { name: "Filter" }).click();
    expect(await cutOff(page)).toEqual([]);
    await page.getByRole("button", { name: "Filter" }).click();
    await row(page, /^The Donaudampf/).click();
    expect(await cutOff(page)).toEqual([]);
    await page.getByRole("button", { name: "Change" }).click();
    expect(await cutOff(page)).toEqual([]);
  });
}

test("the lights go around a column's name, and the arrow has room", async ({ page }) => {
  for (const width of [900, 1100]) {
    await page.setViewportSize({ width, height: 700 });
    if (width === 900) await openPage(page, book());
    await goTo(page, "Test cases");
    await page.evaluate(() => document.fonts.ready);
    const names = page.locator(".case-table header button:visible");
    for (let at = 0; at < (await names.count()); at++) {
      await names.nth(at).click();
      const { shows, left, right } = await underLights(names.nth(at));
      expect(shows).toBe(true);
      expect([left, right].map(Math.round)).toEqual([10, 10]);
      const [own, next] = [await names.nth(at).boundingBox(), await names.nth(at + 1).locator("span").boundingBox({ timeout: 100 }).catch(() => null)];
      if (next) expect(own!.x + own!.width).toBeLessThanOrEqual(next.x);
      expect(await cutOff(page)).toEqual([]);
    }
  }
});

test("one is ticked and tested, opened, and marked to be tested again", async ({ page }) => {
  await openPage(page, book());
  await goTo(page, "Test cases");
  await page.getByRole("checkbox", { name: "Buy a loaf" }).click();
  await page.getByRole("button", { name: "Test the one you ticked" }).click();
  expect(await last(page, "start_cases")).toEqual({ project: "Lantern", names: ["loaf"] });
  await expect(page.locator(".cases-page")).toBeHidden();
  await goTo(page, "Test cases");
  await page.getByPlaceholder("Find a test case").fill("loaf baker");
  await page.keyboard.press("Enter");
  await page.getByRole("button", { name: "Mark to test again" }).click();
  await page.keyboard.type("The oven is new");
  await page.keyboard.press("Enter");
  await expect(page.locator(".what-changed")).toContainText("The oven is new");
  expect(await last(page, "test_case_again")).toEqual({ project: "Lantern", name: "loaf", why: "The oven is new" });
});

test("you copy which test case it is, or which of its steps", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  const copied = () => page.evaluate(() => navigator.clipboard.readText());
  await openPage(page, book());
  await goTo(page, "Test cases");
  await row(page, /^Buy a loaf/).click();
  await page.getByRole("button", { name: "Copy for Claude" }).click();
  await expect(page.getByRole("button", { name: "Copied. Paste it to Claude" })).toBeVisible();
  expect(await copied()).toContain('the test case "Buy a loaf"');
  await page.getByRole("button", { name: "Copy this step for Claude" }).click();
  await expect(page.getByRole("button", { name: "Copied", exact: true })).toBeVisible();
  expect(await copied()).toContain('"Buy a loaf in the morning"\nStep 1 of 1, in "Buy a loaf"');
});

test("a check at a step says what the app said, in the test case and in the small box", async ({ page }) => {
  await openPage(page, book());
  await goTo(page, "Test cases");
  await row(page, /^Buy a loaf/).click();
  await expect(page.locator(".should")).toHaveText("It should say 3");
  await page.getByRole("button", { name: "Run bag count bread in the app" }).click();
  await expect(page.locator(".should")).toHaveText("It said 2, and should say 3");
  expect(await last(page, "check_in_app")).toEqual({ project: "Lantern", command: "bag count bread", should: "3", at: null });
});

test("the small box has room for a check", async ({ page }) => {
  await page.setViewportSize({ width: 520, height: 520 });
  const plan = { ...PLAN, project: "Lantern", sections: [{ name: "", about: "", steps: [buy] }], before: {}, answers: {}, on: buy.key };
  await openPage(page, { ...book(), label: "note", noteBox: { ...NOTE_BOX, plan, project: "Lantern", running }, plans: [plan] });
  await expect(page.locator(".should")).toHaveText("It should say 3");
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => setTimeout(done))));
  await page.keyboard.press("3");
  await expect(page.locator(".should")).toHaveText("It said 2, and should say 3");
  await expect(page.locator(".should")).toBeInViewport({ ratio: 1 });
  expect(await cutOff(page)).toEqual([]);
});
