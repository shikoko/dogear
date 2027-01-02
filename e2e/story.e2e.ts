import { expect, type Page, test } from "@playwright/test";
import { part } from "../src/testPlan";
import { testRun } from "../src/testRuns";
import type { TestRun } from "../src/testRunApi";
import { more, openPlan } from "./going";
import { NOTE_BOX, NOTES, OVERVIEW, PLAN, step } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const ASKS = "This starts the miller's quest from the beginning, and the flour that you've ground is gone. Is that fine?";
const mill = step("Ask the miller for work", { sure: ASKS, parts: [part("do", "Start the quest over", ["mill reset"]), part("do", "", ["day 09:00"]), part("see", "The miller waves at you")] });
// Dogear's own question, as nobody wrote one (plan_sure.rs).
const well = step("Look into the well", { sure: "`well reset` resets something in the app. Is that fine?", commands: ["well reset"] });
const plans = (on: string, run?: TestRun) => [{ ...PLAN, project: "Lantern", begun: true, answers: {}, before: {}, on, sections: [{ name: "Morning", about: "", steps: [mill, well] }], ...(run && { run }) }];
const running = (runsCommands: string[]) => [{ project: "Lantern", version: PLAN.version, takesYouThere: true, runsCommands }];
const ALL = ["mill", "well", "day", "story"];
const WHY = "Lantern couldn't bring your story back: You're in the main menu, and it can only be brought back once the town is open.";

const ran = async (page: Page) => (await sent(page)).filter(([command]) => command === "run_in_app").map(([, args]) => args);
const openNotebook = async (page: Page, commands = ALL, run?: TestRun) => {
  await openPage(page, { label: "notebook", overview: { ...OVERVIEW, running: running(commands) }, notes: structuredClone(NOTES), plans: plans(mill.key, run) });
  await openPlan(page, new RegExp(PLAN.title));
  await page.evaluate(() => document.fonts.ready);
};

for (const width of [900, 1240]) {
  test(`the notebook offers your story back after a run that was cut off, in a window ${width} wide`, async ({ page }) => {
    await page.setViewportSize({ width, height: 700 });
    await openPage(page, { label: "notebook", overview: { ...OVERVIEW, storiesAside: [{ project: "Lantern", why: width === 900 ? WHY : "" }] }, notes: structuredClone(NOTES), plans: plans(mill.key) });
    const notice = page.locator(".problem.is-news");
    await expect(notice).toContainText(width === 900 ? WHY : "A test run in Lantern was cut off, so your story is still put aside.");
    for (const name of ["Bring it back", "Not now"]) await expect(notice.getByRole("button", { name })).toBeInViewport({ ratio: 1 });
    expect(await cutOff(page)).toEqual([]);
    await notice.getByRole("button", { name: "Bring it back" }).click();
    await expect(notice).toHaveCount(0);
    expect((await sent(page)).filter(([command]) => command === "bring_story_back")).toEqual([["bring_story_back", { project: "Lantern" }]]);
  });

  test(`you see before a run whether your story is kept, in a window ${width} wide`, async ({ page }) => {
    await page.setViewportSize({ width, height: 700 });
    await openNotebook(page, ["mill", "well", "day"]);
    await more(page, "Run the whole plan without you");
    await expect(page.locator(".in-short")).toContainText("This version can't keep your story safe.");
    await page.getByRole("button", { name: "Start the run" }).click();
    await expect(page.locator(".sure-to-run li")).toHaveCount(3);
    await expect(page.locator(".sure-to-run li").first()).toContainText("what the run changes stays changed");
    expect(await cutOff(page)).toEqual([]);
    expect((await sent(page)).some(([command]) => command === "start_test_run")).toBe(false);
  });

  test(`a command that starts something over asks first, in a window ${width} wide`, async ({ page }) => {
    await page.setViewportSize({ width, height: 700 });
    await openNotebook(page);
    await page.getByRole("button", { name: "Run mill reset in the app" }).click();
    const asks = page.locator(".ask-first");
    await expect(asks).toContainText(ASKS);
    await expect(asks.getByRole("button", { name: "Yes" })).toBeInViewport({ ratio: 1 });
    expect(await cutOff(page)).toEqual([]);
    // The keys of the step wait for the answer.
    await page.keyboard.press("Enter");
    await page.keyboard.press("Escape");
    await expect(asks).toHaveCount(0);
    expect((await sent(page)).some(([command]) => command === "answer_step")).toBe(false);
    expect(await ran(page)).toEqual([]);
    await page.getByRole("button", { name: "Run mill reset in the app" }).click();
    await page.keyboard.press("y");
    await expect(page.getByRole("button", { name: "mill reset worked" })).toBeVisible();
    await page.getByRole("button", { name: "Run day 09:00 in the app" }).click();
    await expect.poll(() => ran(page)).toEqual([{ project: "Lantern", command: "mill reset", sure: true }, { project: "Lantern", command: "day 09:00", sure: false }]);
  });
}

test("a run says when your story is coming back", async ({ page }) => {
  await openNotebook(page, [], testRun([], { ended: "", on: well.key, back: true }));
  await more(page, "See the test run");
  await expect(page.getByRole("heading", { name: "Your story is coming back" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Stop it" })).toHaveCount(0);
  expect(await cutOff(page)).toEqual([]);
});

test("the small box asks first too, and has room for the question", async ({ page }) => {
  await page.setViewportSize({ width: 520, height: 520 });
  const [its] = plans(mill.key);
  await openPage(page, { label: "note", overview: { ...OVERVIEW, running: running(ALL) }, notes: [], plans: [its!], noteBox: { ...NOTE_BOX, plan: its!, project: "Lantern", running: running(ALL) } });
  // The keys work once the step is there.
  await expect(page.locator(".command", { hasText: "mill reset" })).toBeVisible();
  await page.keyboard.press("1");
  const asks = page.locator(".part.asks");
  await expect(asks).toHaveText(ASKS);
  await expect(asks).toBeInViewport({ ratio: 1 });
  await expect(page.locator("footer")).toBeInViewport({ ratio: 1 });
  expect(await cutOff(page)).toEqual([]);
  await page.keyboard.press("2");
  await page.keyboard.press("n");
  await expect(asks).toHaveCount(0);
  expect(await ran(page)).toEqual([]);
  await page.keyboard.press("1");
  await page.keyboard.press("y");
  await expect.poll(() => ran(page)).toEqual([{ project: "Lantern", command: "mill reset", sure: true }]);
});

test("the line over the app says that your story is coming back", async ({ page }) => {
  await page.setViewportSize({ width: 720, height: 96 });
  await openPage(page, { label: "strip", others: { told_run: { command: "", state: "running", seconds: 0, shortcut: "Alt+A", step: { at: 0, of: 0, title: "", back: true } } } });
  await expect(page.getByText("Your story is coming back")).toBeInViewport({ ratio: 1 });
  await expect(page.getByText("stops it")).toHaveCount(0);
});
