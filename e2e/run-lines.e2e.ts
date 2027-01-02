import { expect, type Page, test } from "@playwright/test";
import { part } from "../src/testPlan";
import { ran, testRun } from "../src/testRuns";
import type { TestRun } from "../src/testRunApi";
import { more, openPlan } from "./going";
import { NOTE_BOX, NOTES, OVERVIEW, PLAN, step } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const SURE = "This starts the baker's quest from the beginning, and empties your bag. Is that fine?";
const ring = step("Ring the bell until the town is awake", {
  sure: SURE,
  parts: [
    { ...part("repeat", "", ["bell ring"]), times: 5 },
    { ...part("until", "", ["door is open bakery"]), seconds: 120 },
    part("check", "at least 3", ["bell count"]),
    part("write", "", ["people where ana"]),
    part("see", "Ana comes out of the bakery"),
  ],
});
const lamps = step("Light every lamp on the quay", { commands: Array.from({ length: 40 }, (_, at) => `lamp on ${at + 1}`) });
const SAYS = { "bell count": "4", "people where ana": "Bakery", "door is open bakery": "no" };
const plans = (on: string, run?: TestRun) => [{ ...PLAN, project: "Lantern", begun: true, answers: {}, before: {}, on, sections: [{ name: "Morning", about: "", steps: [ring, lamps] }], ...(run && { run }) }];
const overview = { ...OVERVIEW, running: [{ project: "Lantern", version: PLAN.version, takesYouThere: true, runsCommands: ["bell", "door", "people", "lamp", "story"] }] };

/** What the run was started with. */
const started = async (page: Page) => (await sent(page)).find(([command]) => command === "start_test_run")?.[1];
const openNotebook = async (page: Page, run?: TestRun) => {
  await openPage(page, { label: "notebook", overview, notes: structuredClone(NOTES), plans: plans(ring.key, run), says: SAYS });
  await openPlan(page, new RegExp(PLAN.title));
  await page.evaluate(() => document.fonts.ready);
};

for (const width of [900, 1240]) {
  test(`the lines for a run work by hand too, in a window ${width} wide`, async ({ page }) => {
    await page.setViewportSize({ width, height: 760 });
    await openNotebook(page);
    await expect(page.locator(".should")).toHaveText(["5 times", "It can take 2 min", "It should say at least 3", "Dogear writes down what it says"]);
    for (const text of ["bell ring", "door is open bakery", "people where ana"]) await page.locator(".step-parts .command", { hasText: text }).click();
    await expect(page.locator(".should")).toHaveText(["5 times", "It said no, so not yet", "It should say at least 3", "It said Bakery"]);
    expect((await sent(page)).filter(([command]) => command === "run_in_app")).toHaveLength(5);
    expect(await cutOff(page)).toEqual([]);
  });

  test(`a run asks once before it starts, in a window ${width} wide`, async ({ page }) => {
    await page.setViewportSize({ width, height: 760 });
    await openNotebook(page);
    await more(page, "Run the whole plan without you");
    await page.getByRole("button", { name: "Start the run" }).click();
    await expect(page.locator(".sure-to-run")).toContainText(SURE);
    await expect(page.getByRole("button", { name: "Yes, start it" })).toBeInViewport({ ratio: 1 });
    expect(await cutOff(page)).toEqual([]);
    await page.keyboard.press("n");
    await page.getByRole("button", { name: "Step 1" }).click();
    await more(page, "Run this step without you");
    await page.keyboard.press("Enter");
    await expect(page.locator(".alone")).toContainText(SURE);
    expect(await cutOff(page)).toEqual([]);
    expect(await started(page)).toBeUndefined();
    await page.keyboard.press("y");
    await expect(page.locator(".alone")).toContainText("Dogear is doing this step");
    expect(await started(page)).toMatchObject({ step: ring.key, seen: ["story keep", SURE, "bell ring (5 times)", "door is open bakery", "bell count", "people where ana", "story back"] });
  });

  test(`its films say how fast it ran and what was written down, in a window ${width} wide`, async ({ page }) => {
    await page.setViewportSize({ width, height: 760 });
    const commands = [{ command: "bell ring", times: 5 }, { command: "door is open bakery", waited: 74, said: "yes" }, { command: "bell count", should: "at least 3", said: "5", right: true }, { command: "people where ana", written: true, said: "Bakery" }];
    await openNotebook(page, testRun([ran(ring.key, { commands, speed: { usual: 58.4, lowest: 31 } }), ran(lamps.key, { commands: [{ command: "lamp on 1", refused: "The lamp is broken." }] })]));
    await expect(page.locator(".step-film")).toContainText("58 fps, 31 at the slowest");
    await expect(page.locator(".should")).toHaveText(["5 times", "It said yes, after 1 min 14 s", "It said 5, as it should", "It said Bakery"]);
    await more(page, "See the test run");
    await expect(page.locator(".ran-step").first()).toContainText("people where ana: Bakery");
    expect(await cutOff(page)).toEqual([]);
  });
}

test("the small box has room for more than nine commands, and 0 goes on with them", async ({ page }) => {
  await page.setViewportSize({ width: 520, height: 520 });
  const [its] = plans(lamps.key);
  await openPage(page, { label: "note", overview, notes: [], plans: [its!], noteBox: { ...NOTE_BOX, plan: its!, project: "Lantern", running: overview.running } });
  const last = page.locator(".command", { hasText: "lamp on 40" });
  await expect(last).not.toBeInViewport();
  await expect(page.locator("footer")).toBeInViewport({ ratio: 1 });
  for (const key of ["9", "0", "0"]) await page.keyboard.press(key);
  await expect.poll(async () => (await sent(page)).filter(([command]) => command === "run_in_app").map(([, args]) => (args as { command: string }).command)).toEqual(["lamp on 9", "lamp on 10", "lamp on 11"]);
  await expect(page.locator(".command", { has: page.locator("kbd", { hasText: /^0$/ }) })).toHaveText("0 lamp on 12");
  await expect(page.locator(".command", { hasText: "lamp on 11" })).toBeInViewport({ ratio: 1 });
  await last.click();
  await expect(last).toHaveClass(/is-worked/);
});
