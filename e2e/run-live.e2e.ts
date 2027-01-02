import { expect, type Page, test } from "@playwright/test";
import { part } from "../src/testPlan";
import { ran, testRun } from "../src/testRuns";
import type { Live, TestRun } from "../src/testRunApi";
import { more, openPlan } from "./going";
import { NOTE_BOX, NOTES, OVERVIEW, PLAN, step } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const SQUARE = "Stand on the Donaudampfschifffahrtsgesellschaftsplatz with a crowd about, and look at the well in the middle of it";
const LONG = "crowd fill --from TheGardenOfForgottenThings/Square/Well/Left --people 20 --at 21:00 --and-wait-until-they-are-all-there";
const square = step(SQUARE, {
  parts: [part("do", "Make it a clear day", ["day 12:00", "weather clear"]), part("there", "", ["go square"]), part("do", "Have more people there", [LONG]), part("do", "Stand still as they come by"), part("wait", "60 seconds"), part("do", "Turn around slowly"), part("do", "", ["stat unit"])],
});
const plans = (run?: TestRun) => [{ ...PLAN, project: "Lantern", begun: true, answers: {}, before: {}, on: square.key, sections: [{ name: "The square", about: "", steps: [square, step("Light the lamps", { commands: ["lamps on"] })] }], ...(run && { run }) }];
const running = [{ project: "Lantern", version: PLAN.version, takesYouThere: true, runsCommands: ["day", "weather", "go", "crowd", "stat", "story"] }];
const DID = [{ command: "day 12:00" }, { command: "weather clear" }, { command: "go square", place: true }, { command: LONG }];
const going = testRun([], { ended: "", on: square.key, of: [square.key], part: true });
const over = testRun([ran(square.key, { commands: [...DID, { command: "stat unit" }] })], { on: square.key, of: [square.key], part: true });
const live = (rest: Partial<Live> = {}): Live => ({ project: "Lantern", name: PLAN.name, step: square.key, commands: DID, at: 5, of: 6, waited: 0, now: { command: "", place: false, until: new Date(Date.now() + 42_000).toISOString() }, ...rest });

async function openBox(page: Page, run?: TestRun, now: Live | null = null) {
  await page.setViewportSize({ width: 520, height: 640 });
  const [plan] = plans(run);
  await openPage(page, { label: "note", overview: { ...OVERVIEW, running }, notes: [], plans: [plan!], noteBox: { ...NOTE_BOX, plan: plan!, project: "Lantern", running }, others: { run_live: now } });
  await page.evaluate(() => document.fonts.ready);
}
async function openNotebook(page: Page, run: TestRun, now: Live | null = null) {
  await openPage(page, { label: "notebook", overview: { ...OVERVIEW, running }, notes: structuredClone(NOTES), plans: plans(run), others: { run_live: now } });
  await openPlan(page, new RegExp(PLAN.title));
  await page.evaluate(() => document.fonts.ready);
}
const started = async (page: Page) => (await sent(page)).filter(([command]) => command === "start_test_run").map(([, args]) => args);

test("a step starts from the small box, once you've seen what it does", async ({ page }) => {
  await openBox(page);
  const key = page.getByRole("button", { name: /Run without you/ });
  await expect(key).toBeInViewport({ ratio: 1 });
  // It's clear of the corner that's folded over.
  const [button, fold] = [await key.boundingBox(), await page.locator(".fold").boundingBox()];
  expect(button!.x + button!.width).toBeLessThan(fold!.x);
  expect(await cutOff(page)).toEqual([]);
  await page.keyboard.press("a");
  const box = page.locator(".alone");
  await expect(box).toContainText("Dogear does this step");
  await expect(box).toBeInViewport({ ratio: 1 });
  await expect(page.locator("footer")).toBeInViewport({ ratio: 1 });
  expect(await cutOff(page)).toEqual([]);
  expect(await started(page)).toEqual([]);
  await page.keyboard.press("Escape");
  await expect(box).toHaveCount(0);
  await page.keyboard.press("a");
  await page.keyboard.press("Enter");
  await expect(box).toContainText("Dogear is doing this step");
  expect(await started(page)).toEqual([{ project: "Lantern", name: PLAN.name, step: square.key, seen: ["story keep", "day 12:00", "weather clear", "go square", LONG, "stat unit", "story back"], inBox: true }]);
  // It isn't answered by that.
  expect((await sent(page)).some(([command]) => command === "answer_step")).toBe(false);
});

test("the small box shows live how it goes, and then that it's over", async ({ page }) => {
  await openBox(page, going, live());
  await expect(page.locator(".alone")).toContainText("5 of 6");
  await expect(page.locator(".now strong")).toContainText(/\d+ s left/i);
  await expect(page.locator(".command.is-worked")).toHaveCount(4);
  await expect(page.getByRole("button", { name: /Stop it/ })).toBeInViewport({ ratio: 1 });
  expect(await cutOff(page)).toEqual([]);
  await openBox(page, over);
  await expect(page.locator(".alone")).toContainText("Dogear is done with this step");
  await expect(page.locator(".alone li")).toHaveText(["Stand still as they come by", "Turn around slowly"]);
  await expect(page.locator(".command.is-worked")).toHaveCount(5);
  await expect(page.locator(".alone")).toBeInViewport({ ratio: 1 });
  expect(await cutOff(page)).toEqual([]);
});

for (const width of [900, 1240]) {
  test(`the notebook shows live how a run goes, and that it's over, in a window ${width} wide`, async ({ page }) => {
    await page.setViewportSize({ width, height: 620 });
    await openNotebook(page, going, live());
    await expect(page.locator(".alone")).toContainText("5 of 6");
    await expect(page.locator(".wait-now")).toContainText(/\d+ s left/);
    expect(await cutOff(page)).toEqual([]);
    await more(page, "See the test run");
    await expect(page.locator(".ran-step .live-line")).toContainText("Waiting");
    expect(await cutOff(page)).toEqual([]);
    await openNotebook(page, going, live({ commands: DID.slice(0, 3), at: 4, now: { command: LONG, place: false, until: null } }));
    await expect(page.locator(".live-line code")).toHaveText(LONG);
    expect(await cutOff(page)).toEqual([]);
    await openNotebook(page, over);
    await expect(page.locator(".alone")).toContainText("Dogear is done with this step");
    await expect(page.locator(".step-parts .left-out")).toHaveCount(2);
    expect(await cutOff(page)).toEqual([]);
  });
}

test("you see that it's over, also if you were further down or at another page", async ({ page }) => {
  await page.setViewportSize({ width: 900, height: 520 });
  await openNotebook(page, going, live());
  await page.locator(".body").evaluate((body) => body.parentElement!.querySelectorAll("*").forEach((it) => it.scrollTo(0, 9999)));
  await page.getByRole("button", { name: "Stop it" }).click();
  await expect(page.getByRole("button", { name: /^Done/ })).toBeVisible();
  await openNotebook(page, going, live());
  await page.getByRole("button", { name: "Notes", exact: false }).first().click();
  await page.evaluate(() => (window as unknown as { __TAURI_INTERNALS__: { invoke: (command: string) => Promise<unknown> } }).__TAURI_INTERNALS__.invoke("stop_test_run"));
  const line = page.locator(".problem.is-news");
  await expect(line).toContainText("stopped early");
  await line.getByRole("button", { name: "See how it went" }).click();
  await expect(line).toHaveCount(0);
  await expect(page.getByRole("heading", { level: 1 })).toContainText("Stand on the");
});
