import { expect, type Page, test } from "@playwright/test";
import type { Plan } from "../src/planApi";
import { NOTES, OVERVIEW, PLAN } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const TITLES = [
  "The lamps come on at dusk",
  "Walking in the rain",
  "The sea at night, from the harbour wall and from the small boats that go around it",
  "The baker's new words",
  "Boats in the harbour",
  "The well and its echo",
  "Cats on the roofs",
  "The market on Sunday",
  "The bell tower",
  "Fog in the valley",
  "The night ferry",
  "Saving and loading",
];
const steps = PLAN.sections.flatMap((it) => it.steps);
const [first, ...rest] = steps;
const all = Object.fromEntries(steps.map((it) => [it.key, { verdict: "done" as const, told: true }]));

/** Twelve plans. The first is finished, you ended the second, and you're in the third. */
const plans = TITLES.map((title, at): Plan => {
  const it = { ...structuredClone(PLAN), name: `plan-${at + 1}`, title, round: "The big build", part: { number: at + 1, of: null }, before: {} };
  if (at === 0) return { ...it, answers: all, on: "" };
  if (at === 1) return { ...it, answers: {}, ended: true, on: "" };
  if (at === 2) return { ...it, answers: { [first.key]: { verdict: "done" } }, on: rest[0].key };
  return { ...it, answers: {}, begun: false, on: first.key };
});
const alone = { ...PLAN, name: "alone", title: "Rainy evenings" };

async function openRound(page: Page) {
  await openPage(page, { label: "notebook", overview: OVERVIEW, notes: NOTES, plans: [...plans, alone] });
  await page.getByRole("navigation").getByRole("button", { name: /^The big build/ }).click();
}

test("a round is one row, and its page has every plan in order", async ({ page }) => {
  await openRound(page);
  const sidebar = page.getByRole("navigation");
  await expect(sidebar.getByRole("button", { name: "The big build 2/12" })).toHaveAttribute("aria-pressed", "true");
  await expect(sidebar.getByRole("button", { name: "Walking in the rain" })).toBeHidden();
  await expect(page.getByRole("heading", { name: "The big build" })).toBeVisible();
  await expect(page.getByText(`2 of 12 plans, 6 of ${12 * steps.length} steps`)).toBeVisible();
  await expect(page.locator(".round-page li b")).toHaveText(TITLES);

  // On with the one you're in, and back.
  await page.keyboard.press("Enter");
  await expect(page.locator(".plan-bar b")).toHaveText(TITLES[2]);
  await expect(page.locator(".step[aria-current=true]")).toContainText("Tell me it's done");
  await page.getByRole("button", { name: "3 of 12 in The big build" }).click();
  await expect(page.getByRole("heading", { name: "The big build" })).toBeVisible();

  // A light goes to its step.
  await page.locator(".round-page li").nth(5).locator(".lights u").nth(2).click();
  await expect(page.locator(".plan-bar b")).toHaveText(TITLES[5]);
  await expect(page.locator(".step[aria-current=true]")).toContainText("The lamps come on");
});

for (const [width, height] of [[760, 480], [1100, 740], [1920, 1080]] as const) {
  test(`a round's page fits at ${width} x ${height}`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    await openRound(page);
    expect(await cutOff(page)).toEqual([]);
    const rows = page.locator(".round-page li");
    await expect(rows).toHaveCount(12);
    // The lights and the numbers line up from row to row.
    const ends = await rows.locator(".lights").evaluateAll((them) => them.map((it) => Math.round(it.getBoundingClientRect().right)));
    expect(new Set(ends).size).toBe(1);
    await rows.last().scrollIntoViewIfNeeded();
    await expect(rows.last()).toBeInViewport({ ratio: 1 });
    await rows.last().getByRole("button").first().click();
    await expect(page.locator(".plan-bar h1")).toHaveText(TITLES[11]);
    expect(await cutOff(page)).toEqual([]);
  });
}

for (const width of [760, 1100]) {
  test(`all of a plan's row opens it, and an hourglass has room in it, at ${width}`, async ({ page }) => {
    await page.setViewportSize({ width, height: 740 });
    const long = { ...plans[2], notReady: "a fix is being merged" };
    await openPage(page, { label: "notebook", overview: OVERVIEW, notes: NOTES, plans: [plans[0], plans[1], long, plans[3]] });
    await page.getByRole("navigation").getByRole("button", { name: /^The big build/ }).click();
    const row = page.locator(".round-page li").nth(2);
    const sign = row.getByTitle("Not ready yet: a fix is being merged");
    const [around, wait, name] = [await row.boundingBox(), await sign.boundingBox(), await row.locator("b").boundingBox()];
    const end = await page.locator(".round-page .far").last().boundingBox();
    expect(Math.round(wait!.x + wait!.width)).toBe(Math.round(end!.x + end!.width));
    expect(name!.x + name!.width).toBeLessThan(wait!.x);
    // The corners under the pointer are the row's. They come once the page has noticed the pointer.
    await row.hover({ position: { x: around!.width - 4, y: 4 } });
    const corners = () =>
      row.getByRole("button").evaluate((it) => {
        const { width, height, backgroundImage } = getComputedStyle(it, "::after");
        return { width: Math.round(parseFloat(width)), height: Math.round(parseFloat(height)), lit: backgroundImage !== "none" };
      });
    await expect.poll(corners).toEqual({ width: Math.round(around!.width), height: Math.round(around!.height), lit: true });
    await sign.click();
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("This plan isn't ready yet");
  });

  test(`a plan that a round replaces is in the archive until you put it back, at ${width}`, async ({ page }) => {
    await page.setViewportSize({ width, height: 740 });
    const old = { ...PLAN, name: "old", title: "The harbour", archived: true, newer: ["plan-3", "plan-4"] };
    await openPage(page, { label: "notebook", overview: OVERVIEW, notes: NOTES, plans: [old, ...plans] });
    const sidebar = page.getByRole("navigation");
    await sidebar.getByRole("button", { name: "Archive 1" }).click();
    await sidebar.getByRole("button", { name: "The harbour" }).click();
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("This plan is in the archive");
    expect(await cutOff(page)).toEqual([]);
    await page.getByRole("button", { name: /^Go to the round/ }).click();
    await expect(page.getByRole("heading", { name: "The big build" })).toBeVisible();
    await sidebar.getByRole("button", { name: "The harbour" }).click();
    await page.getByRole("button", { name: "Put it back" }).click();
    await expect(sidebar.getByRole("button", { name: /^Archive/ })).toBeHidden();
    expect((await sent(page)).find(([command]) => command === "put_plan_back")?.[1]).toEqual({ project: "Lantern", name: "old" });
    await expect(page.locator(".plan-bar b").first()).toHaveText("The harbour");
    await expect(page.getByRole("button", { name: "End plan" })).toBeVisible();
  });
}
