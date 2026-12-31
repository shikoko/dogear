import { expect, type Page, test } from "@playwright/test";
import { part } from "../src/testPlan";
import { NOTE_BOX, PLAN, step } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const walk = [
  part("do", "Go to the bakery"),
  part("do", "Make it day", ["day 14:30"]),
  part("do", "Fill the queue", ["queue fill 12"]),
  part("wait", "until the queue reaches the door"),
  part("do", "Walk to the kitchen through the people, without pushing the bench"),
  part("see", "They step aside, and nobody ends up inside the counter"),
  part("see", "You're in the kitchen within 10 seconds, and the queue closes behind you"),
];
const steps = [
  step("The bench is gone"),
  step("Walk past a full queue", { parts: walk }),
  step("Walk past it all day", { parts: [...walk, ...walk, ...walk, ...walk] }),
  step("Try all the weather", { commands: Array.from({ length: 9 }, (_, at) => `weather rain ${at}`) }),
  step("The well is full"),
];
const plan = { ...PLAN, before: {}, sections: [{ name: "The bakery", about: "", steps }], on: steps[0]!.key };

const tall = (page: Page) => page.locator(".note").evaluate((it: HTMLElement) => it.offsetHeight);
/** How much of the step is out of sight. */
const hidden = (page: Page) => page.locator(".what").evaluate((it) => it.scrollHeight - it.clientHeight);
const shows = (page: Page, words: string) => expect(page.locator(".note .what")).toContainText(words);

async function open(page: Page, on = plan.on) {
  await page.setViewportSize({ width: 520, height: 520 });
  const shown = { ...structuredClone(plan), on };
  await openPage(page, { label: "note", noteBox: { ...NOTE_BOX, plan: shown, project: "Lantern" }, plans: [shown] });
}

test("the small box is as tall as its step", async ({ page }) => {
  await open(page);
  await shows(page, "The bench is gone");
  expect(await tall(page)).toBe(212);
  await page.keyboard.press("ArrowRight");
  await expect.poll(() => tall(page)).toBeGreaterThan(260);
  await shows(page, "Walk past a full queue");
  expect(await hidden(page)).toBe(0);
  expect(await cutOff(page)).toEqual([]);
  // Its window is taller, and the app is told where the box begins. What's above it is the app behind.
  expect((await sent(page)).at(-1)).toEqual(["fit_note", { height: await tall(page) }]);
  expect(await page.locator(".note").evaluate((it) => innerHeight - it.getBoundingClientRect().bottom)).toBe(0);
  // Clicking in the app adds a line to the box. There's just room for it, so the box keeps its size.
  const [asked, height] = [(await sent(page)).length, await tall(page)];
  await page.evaluate(() => {
    document.hasFocus = () => false;
    window.dispatchEvent(new Event("blur"));
  });
  await expect(page.locator(".no-keys")).toBeVisible();
  expect(await hidden(page)).toBe(0);
  expect(await page.evaluate(() => document.querySelector(".what")!.clientHeight - document.querySelector<HTMLElement>(".all")!.offsetHeight)).toBeLessThan(3);
  expect([(await sent(page)).length, await tall(page)]).toEqual([asked, height]);
  await page.keyboard.press("ArrowLeft");
  await expect.poll(() => tall(page)).toBe(212);
  await shows(page, "The bench is gone");
});

test("a very long step takes half of the screen, and scrolls a little at a time", async ({ page }) => {
  await open(page, steps[2]!.key);
  await expect.poll(() => tall(page)).toBe(520);
  await shows(page, "Walk past it all day");
  const what = page.locator(".what");
  await what.hover();
  await page.mouse.wheel(0, 100);
  const far = () => what.evaluate((it) => it.scrollTop / it.clientHeight);
  await expect.poll(far).toBeGreaterThan(0);
  expect(await far()).toBeLessThan(0.3);
});

test("all nine commands of a step are in sight", async ({ page }) => {
  await open(page, steps[3]!.key);
  await shows(page, "Try all the weather");
  await expect(page.locator(".command")).toHaveCount(9);
  for (const command of await page.locator(".command").all()) await expect(command).toBeInViewport({ ratio: 1 });
  expect(await page.locator(".commands").evaluate((it) => it.scrollHeight - it.clientHeight)).toBe(0);
});

test("the box has a note's size again for what's wrong at a step, and is ready to type in", async ({ page }) => {
  await open(page, steps[1]!.key);
  await expect.poll(() => tall(page)).toBeGreaterThan(260);
  await shows(page, "Walk past a full queue");
  await page.keyboard.press("w");
  await expect(page.getByLabel("What's wrong?")).toBeFocused();
  await page.keyboard.type("They push me");
  await expect.poll(() => tall(page)).toBe(212);
  await expect(page.getByLabel("What's wrong?")).toHaveValue("They push me");
  await page.keyboard.press("Escape");
  await expect.poll(() => tall(page)).toBeGreaterThan(260);
  await shows(page, "Walk past a full queue");
});

test("the box always shows, and has its new size as soon as its new step", async ({ page }) => {
  await open(page);
  await shows(page, "The bench is gone");
  // As often as the screen is drawn: how tall the box is, how much of it is seen, and the step in it.
  await page.evaluate(() => {
    const seen: string[] = [];
    Object.assign(window, { seen });
    const look = () => {
      const box = document.querySelector<HTMLElement>(".note");
      const words = box?.querySelector(".what p, .what .text")?.textContent ?? box?.querySelector(".what")?.textContent?.slice(0, 30);
      const now = box ? `${box.offsetHeight} ${getComputedStyle(box).opacity} ${words}` : "gone";
      if (seen.at(-1) !== now) seen.push(now);
      requestAnimationFrame(look);
    };
    look();
  });
  await page.keyboard.press("ArrowRight");
  await shows(page, "Walk past a full queue");
  // It has to be drawn once before the next key.
  await page.waitForFunction(() => (window as unknown as { seen: string[] }).seen.length > 1);
  // The shortcut again, from the app: it's asked for again, with the same step.
  await page.evaluate(() => (window as unknown as { tell: (event: string) => void }).tell("note-box"));
  await page.keyboard.press("ArrowLeft");
  await shows(page, "The bench is gone");
  await page.waitForTimeout(100);
  const seen = await page.evaluate(() => (window as unknown as { seen: string[] }).seen);
  expect(seen.filter((it) => it === "gone" || !/^\d+ 1 /.test(it))).toEqual([]);
  expect(seen).toHaveLength(3);
});

test("the box is as tall as its step, also if the app can't be told", async ({ page }) => {
  await page.setViewportSize({ width: 520, height: 520 });
  const shown = { ...plan, on: steps[1]!.key };
  await openPage(page, { label: "note", noteBox: { ...NOTE_BOX, plan: shown }, plans: [shown], fails: { fit_note: "No window" } });
  await shows(page, "Walk past a full queue");
  expect(await hidden(page)).toBe(0);
});
