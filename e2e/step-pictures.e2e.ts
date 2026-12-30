import { expect, type Page, test } from "@playwright/test";
import type { Plan, Step } from "../src/planApi";
import { part } from "../src/testPlan";
import { NOTE_BOX, NOTES, OVERVIEW, PLAN, step } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const picture = (words = "") => part("picture", words);
const parts = [
  part("do", "Go to the town square"),
  part("there", "", ["go square"]),
  part("do", "Show how long a frame takes", ["stat unit"]),
  part("do", "Make it rain", ["weather rain"]),
  picture(),
  part("do", "Stop the rain", ["weather clear"]),
  picture(),
  part("see", "Draw and GPU are each a millisecond more in the rain, at most"),
];
const rate = step("Compare the frame rate with and without rain", { parts });
const plain = step("Compare the frame rate", { parts: parts.filter((it) => it.what !== "picture") });
const running = [{ project: "Lantern", version: "0.4.12", takesYouThere: true, runsCommands: ["go", "stat", "weather"] }];
const planOf = (on: Step, rest: Partial<Plan> = {}): Plan => ({ ...PLAN, sections: [{ name: "In the square", about: "", steps: [step("Look around"), on, step("Look again")] }], before: {}, on: on.key, ...rest });
/** What each picture was taken after. */
const afters = async (page: Page) =>
  (await sent(page)).flatMap(([command, args]) => (command === "take_picture" ? [(args as { after: { number: number } }).after.number] : []));

async function openBox(page: Page, plan: Plan, rest: Partial<typeof NOTE_BOX> = {}) {
  await page.setViewportSize({ width: 520, height: 520 });
  await openPage(page, { label: "note", noteBox: { ...NOTE_BOX, plan, project: "Lantern", running, ...rest }, plans: [plan] });
  await expect(page.locator(".note:not(.resizing) .what")).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
}
async function openNotebook(page: Page, plan: Plan) {
  await openPage(page, { label: "notebook", overview: { ...OVERVIEW, running }, notes: NOTES, plans: [plan] });
  await page.getByRole("navigation").getByRole("button", { name: /^Rainy evenings/ }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(rate.text);
}
/** What there is on each line of the small box: its words, its commands, and its pictures as a star. */
const lines = (page: Page) =>
  page.locator(".what .part").evaluateAll((all) => all.map((it) => it.textContent.trim() + "*".repeat(it.querySelectorAll("img").length)));

test("P takes the pictures that the plan asks for, and they stay beside them", async ({ page }) => {
  await openBox(page, planOf(rate));
  for (const key of ["1", "2", "3"]) await page.keyboard.press(key);
  await expect(page.locator(".command.is-worked")).toHaveCount(3);
  await page.keyboard.press("p");
  await expect(page.locator(".small-shot")).toHaveCount(1);
  await page.keyboard.press("6");
  await expect(page.locator(".small-shot")).toHaveCount(2);
  expect(await afters(page)).toEqual([4, 6]);
  expect((await lines(page)).slice(2, 4)).toEqual(["Make it rain3 weather rain4 Take picture*", "Stop the rain5 weather clear6 Take picture*"]);
  // The box is as tall as it was, and nothing in it is cut off.
  await expect.poll(() => page.locator(".what").evaluate((it) => it.scrollHeight - it.clientHeight)).toBe(0);
  expect(await cutOff(page)).toEqual([]);
});

test("a step that asks for none can have pictures too, also from before you do anything", async ({ page }) => {
  await openBox(page, planOf(plain));
  await page.keyboard.press("p");
  await expect(page.locator(".shot-row .small-shot")).toHaveCount(1);
  for (const [index, key] of ["3", "4"].entries()) {
    await page.keyboard.press(key);
    await page.keyboard.press("p");
    await expect(page.locator(".small-shot")).toHaveCount(index + 2);
  }
  expect(await afters(page)).toEqual([0, 3, 4]);
  expect((await lines(page)).slice(2)).toEqual(["Make it rain3 weather rain*", "Stop the rain4 weather clear*", parts.at(-1)?.text, "*"]);
});

test("the keys of the small box fit on one line", async ({ page }) => {
  const note = NOTES.find((it) => it.note.status === "check");
  for (const more of [{}, { asks: "Is it as fast?" }, { note: note?.id ?? "" }]) {
    for (const goes of [true, false]) {
      const checks = more.note ? (note ?? null) : null;
      await openBox(page, planOf({ ...rate, ...more }), { checks, running: goes ? running : [] });
      await expect(page.locator("footer")).toContainText(goes ? "Go there" : "Copy spot");
      const keys = await page.locator("footer button").evaluateAll((all) => all.map((it) => Math.round(it.getBoundingClientRect().top)));
      expect(new Set(keys).size, JSON.stringify([more, goes])).toBe(1);
      // Letters are a little wider on another computer.
      const room = await page.locator("footer .end").evaluate((it) => Number.parseFloat(getComputedStyle(it).marginLeft));
      expect(room, JSON.stringify([more, goes])).toBeGreaterThan(12);
      expect(await cutOff(page)).toEqual([]);
    }
  }
});

for (const [width, height] of [[760, 480], [1100, 740], [1500, 1000]] as const) {
  test(`the notebook has them side by side, at ${width} x ${height}`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    await openNotebook(page, planOf(rate));
    const take = page.getByRole("button", { name: "Take picture" });
    await expect(take).toHaveCount(2);
    await take.first().click();
    await expect(page.locator("figure")).toHaveCount(1);
    // The page read it again, so its button has a tick.
    await expect(take).toHaveCount(2);
    await page.getByRole("button", { name: "Take picture", exact: true }).click();
    await expect(page.locator("figcaption")).toHaveText(["Make it rain", "Stop the rain"]);
    const tops = () => page.locator("figure").evaluateAll((all) => all.map((it) => Math.round(it.getBoundingClientRect().top)));
    if (width > 1000) expect(new Set(await tops()).size).toBe(1);
    await page.getByTitle("Show it large").last().click();
    expect(new Set(await tops()).size).toBe(2);
    expect(await cutOff(page)).toEqual([]);
    await page.getByRole("button", { name: "Move to the Recycle Bin" }).last().click();
    await expect(page.locator("figcaption")).toHaveText(["Make it rain"]);
  });
}
