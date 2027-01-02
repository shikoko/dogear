import { expect, type Page, test } from "@playwright/test";
import type { RanStep, TestRun } from "../src/testRunApi";
import { ran, testRun } from "../src/testRuns";
import { testCase } from "../src/testCases";
import { part } from "../src/testPlan";
import { underLights } from "./lights";
import { more, openPlan } from "./going";
import { NOTES, OVERVIEW, PLAN, step } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const LONG = "The Donaudampfschifffahrtsgesellschaftskapitän buys bread at night, and pays for all of it with the coins from the well";
const COMMAND = "shop buy bread --from TheGardenOfForgottenThings/Bakery/Counter/Left --coins 16 --at 21:00 --and-wait-until-it-is-wrapped";
const bell = step("Ring the bell", { parts: [part("there", "", ["go tower"]), part("do", "Ring it", ["bell ring"]), part("check", "3", ["bell count"]), part("do", "Listen to it")] });
const bread = step(LONG, { parts: [part("do", "Buy it", [COMMAND]), part("check", LONG, ["bag say bread"])] });
const cat = step("Ask about the cat");
const STEPS = [bell, bread, cat, step("Light the lamps", { commands: ["lamps on"] })];
const SHUT = "The shop is shut until the morning, and nobody knows where the baker went with the key to the back door";
const all: RanStep[] = [
  ran(bell.key, { commands: [{ command: "go tower", place: true }, { command: "bell ring" }, { command: "bell count", should: "3", said: "2", right: false }], lines: 5, wrong: 2, errors: [{ number: 3, text: `Error: ${LONG}`, error: true }] }),
  ran(bread.key, { film: "", picture: "", unfilmed: "The video couldn't be made.", commands: [{ command: COMMAND, refused: SHUT }] }),
];
const book = (run?: TestRun) => ({
  label: "notebook" as const,
  overview: { ...OVERVIEW, running: [{ project: "Lantern", version: "0.5.2", takesYouThere: true, runsCommands: ["go", "bell", "shop", "bag", "lamps", "story"] }] },
  notes: structuredClone(NOTES),
  plans: [{ ...PLAN, project: "Lantern", begun: false, answers: {}, before: {}, on: bell.key, sections: [{ name: "Bells and bread in the evening", about: "", steps: STEPS }], ...(run && { run }) }],
  cases: [testCase("bell", { title: "Ring the bell" })],
  others: { printed_in_run: [{ number: 2, text: "Bell: rang", error: false }, { number: 3, text: `Error: ${LONG}`, error: true }] },
});
/** At the first step of the plan, with nothing to run yet. */
const openBell = async (page: Page, runsCommands: string[], run?: TestRun) => {
  const its = book(run);
  await openPage(page, { ...its, overview: { ...its.overview, running: runsCommands.length ? [{ project: "Lantern", version: "0.5.2", takesYouThere: true, runsCommands }] : [] }, plans: its.plans.map((it) => ({ ...it, begun: true })) });
  await openPlan(page, new RegExp(PLAN.title));
  await page.evaluate(() => document.fonts.ready);
};
const openRun = async (page: Page, run?: TestRun) => {
  await openPage(page, book(run));
  await page.getByRole("button", { name: /^Test cases/ }).click();
  await page.getByRole("button", { name: "Run without you" }).click();
  await page.evaluate(() => document.fonts.ready);
};

for (const width of [900, 1100, 1240]) {
  test(`everything a run does, and what came of it, fits in a window ${width} wide`, async ({ page }) => {
    await page.setViewportSize({ width, height: 700 });
    await openRun(page);
    await expect(page.getByText(COMMAND)).toBeVisible();
    await expect(page.getByRole("button", { name: "Start the run" })).toBeInViewport({ ratio: 1 });
    expect(await cutOff(page)).toEqual([]);
  });
  test(`its films fit in a window ${width} wide`, async ({ page }) => {
    await page.setViewportSize({ width, height: 700 });
    await openRun(page, testRun(all, { cut: "closed" }));
    await expect(page.getByText("Lantern closed at step 2")).toBeVisible();
    await expect(page.getByRole("button", { name: "Go through them" })).toBeInViewport({ ratio: 1 });
    expect(await cutOff(page)).toEqual([]);
  });
}

test("a run starts with everything that was on the page, and can be stopped", async ({ page }) => {
  await openRun(page);
  expect((await sent(page)).some(([command]) => command === "start_test_run")).toBe(false);
  await page.keyboard.press("Enter");
  await expect(page.getByText("The run goes on")).toBeVisible();
  const [, args] = (await sent(page)).find(([command]) => command === "start_test_run") ?? [];
  expect(args).toEqual({ project: "Lantern", name: PLAN.name, step: undefined, seen: ["story keep", "go tower", "bell ring", "bell count", COMMAND, "bag say bread", "lamps on", "story back"], inBox: false });
  await page.getByRole("button", { name: "Stop it" }).click();
  await expect(page.getByText("You stopped it at step 1")).toBeVisible();
});

test("the lights leave a film and what's under it clear", async ({ page }) => {
  await openRun(page, testRun(all));
  const films = page.locator(".ran-step:enabled");
  for (let at = 0; at < (await films.count()); at++) expect(await underLights(films.nth(at))).toMatchObject({ shows: true, covers: [] });
});

for (const [width, height] of [[900, 520], [1240, 800]] as const) {
  test(`only the step you're on runs, in a window ${width} wide`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    await openBell(page, ["go", "bell", "story"]);
    const heading = page.getByRole("heading", { level: 1, name: "Ring the bell" });
    await more(page, "Run this step without you");
    // You're still where you were, and nothing has started.
    await expect(heading).toBeVisible();
    await expect(page.locator(".alone")).toContainText("goes through these lines in Lantern");
    await expect(page.locator(".step-parts > li.is-yours")).toHaveText(/^Listen to it/);
    await expect(page.getByRole("button", { name: "Start" })).toBeInViewport({ ratio: 1 });
    expect(await cutOff(page)).toEqual([]);
    await page.keyboard.press("Escape");
    await expect(page.getByRole("button", { name: /^Done/ })).toBeVisible();
    await more(page, "Run this step without you");
    expect((await sent(page)).some(([command]) => command === "start_test_run")).toBe(false);
    await page.keyboard.press("Enter");
    await expect(page.locator(".alone")).toContainText("Dogear is doing this step");
    const [, args] = (await sent(page)).find(([command]) => command === "start_test_run") ?? [];
    expect(args).toEqual({ project: "Lantern", name: PLAN.name, step: bell.key, seen: ["story keep", "go tower", "bell ring", "bell count", "story back"], inBox: false });
    await page.getByRole("button", { name: "Stop it" }).click();
    await expect(page.getByRole("button", { name: /^Done/ })).toBeVisible();
    await expect(heading).toBeVisible();
    expect((await sent(page)).some(([command]) => command === "answer_step")).toBe(false);
  });
}

test("you see what the app doesn't run before you start", async ({ page }) => {
  await page.setViewportSize({ width: 900, height: 700 });
  await openBell(page, ["go", "bag"]);
  await more(page, "Run the whole plan without you");
  await expect(page.getByText("You're still at step 1")).toBeVisible();
  const half = page.locator(".panel", { hasText: "Dogear does a part" });
  await expect(half).toContainText("Lantern doesn't run bell ring or bell count for Dogear.");
  await expect(half).toContainText(`Lantern doesn't run ${COMMAND} for Dogear.`);
  await expect(page.locator(".panel", { hasText: "Only you can do it" })).toContainText("Lantern doesn't run lamps on for Dogear.");
  expect(await cutOff(page)).toEqual([]);
  await page.getByRole("button", { name: "Step 1" }).click();
  await more(page, "Run this step without you");
  await expect(page.locator(".step-parts > li.is-yours")).toHaveCount(3);
  expect(await cutOff(page)).toEqual([]);
});

test("the app has to be open first", async ({ page }) => {
  await openBell(page, []);
  await more(page, "Run this step without you");
  await expect(page.locator(".alone")).toContainText("Open Lantern first.");
  await expect(page.getByRole("button", { name: "Start" })).toBeDisabled();
  await page.keyboard.press("Enter");
  await page.getByRole("button", { name: "Not now" }).click();
  await more(page, "Run the whole plan without you");
  await expect(page.getByText("Open Lantern first.")).toBeVisible();
  await expect(page.getByRole("button", { name: "Start the run" })).toBeDisabled();
  await page.keyboard.press("Enter");
  expect((await sent(page)).some(([command]) => command === "start_test_run")).toBe(false);
});

test("what's left for you after a run is a list, with the way to each step", async ({ page }) => {
  await page.setViewportSize({ width: 900, height: 700 });
  await openBell(page, ["go", "bell"], testRun(all, { of: [bell.key, bread.key] }));
  await more(page, "See the test run");
  const left = page.locator(".panel", { has: page.getByRole("heading", { name: "Left for you" }) });
  await expect(left.getByRole("listitem")).toHaveCount(2);
  await expect(left).toContainText("Lantern doesn't run lamps on for Dogear.");
  await expect(page.locator(".ran-step")).toHaveCount(2);
  expect(await cutOff(page)).toEqual([]);
  await left.getByRole("listitem").filter({ hasText: "Ask about the cat" }).getByRole("button", { name: "Go to the step" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Ask about the cat" })).toBeVisible();
});

test("a step shows its film, what each command did and the log", async ({ page }) => {
  await openRun(page, testRun(all));
  await page.locator(".ran-step", { hasText: "Ring the bell" }).click();
  await expect(page.locator(".step-film .shot img")).toBeVisible();
  await expect(page.locator(".should.is-wrong")).toHaveText("It said 2, and should say 3");
  await expect(page.locator(".step-film .printed")).not.toContainText("Bell: rang");
  await page.getByRole("button", { name: "Show all" }).click();
  await expect(page.locator(".step-film .printed")).toContainText("Bell: rang");
  expect(await cutOff(page)).toEqual([]);
  await page.getByRole("button", { name: "Play the film" }).click();
  await expect(page.locator(".step-film video")).toBeVisible();
  // It isn't answered by that.
  expect((await sent(page)).some(([command]) => command === "answer_step")).toBe(false);
  await page.getByRole("button", { name: "All of the run" }).click();
  await expect(page.getByText("The run is over")).toBeVisible();
});

test("the line over the app fits a long step", async ({ page }) => {
  await page.setViewportSize({ width: 720, height: 96 });
  const live = { project: "Lantern", name: PLAN.name, step: bread.key, commands: [], at: 12, of: 40, waited: 0, now: { command: COMMAND, place: false, until: new Date(Date.now() + 90_000).toISOString() } };
  await openPage(page, { label: "strip", others: { run_live: live, told_run: { command: "", state: "running", seconds: 0, shortcut: "Ctrl+Alt+Shift+Insert", step: { at: 12, of: 120, title: LONG } } } });
  await expect(page.getByText("Step 12 of 120")).toBeInViewport({ ratio: 1 });
  await expect(page.getByText("stops it")).toBeInViewport({ ratio: 1 });
  await expect(page.getByText("12 of 40")).toBeInViewport({ ratio: 1 });
  await expect(page.locator(".time-left")).toBeInViewport({ ratio: 1 });
  expect(await cutOff(page)).toEqual([]);
});
