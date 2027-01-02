import { expect, type Page, test } from "@playwright/test";
import type { Held, Plan } from "../src/planApi";
import { allSteps, goBack, more, openPlan, top } from "./going";
import { NOTE_BOX, NOTES, OVERVIEW, PLAN } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const minutesAgo = (minutes: number) => Date.now() - minutes * 60_000;
const by = (number: number, name: string, rest: Partial<Held> = {}): Held => ({
  number,
  name,
  mine: number === 1,
  since: minutesAgo(20),
  last: minutesAgo(3),
  lost: false,
  ...rest,
});
const [first, second] = PLAN.sections.flatMap((it) => it.steps);
const some = { [first!.key]: { verdict: "done" as const }, [second!.key]: { verdict: "wrong" as const } };
const free = { on: first!.key, before: {}, shared: true, held: null, answers: {} };

/** A round that Bogdan, Ana and Tom test together: the first one is yours. */
const plans = [
  { title: "The sea at night", ...free, held: by(1, "Bogdan"), answers: { [first!.key]: { verdict: "done" as const } }, on: second!.key },
  { title: "The baker's new words", ...free, held: by(2, "Ana"), answers: some },
  { title: "How walking looks", ...free },
  { title: "The well and its echo, from the bakery down to the harbour", ...free, held: by(3, "Tom") },
].map((it, at): Plan => ({ ...structuredClone(PLAN), ...it, name: `plan-${at + 1}`, round: "The big build", part: { number: at + 1, of: null } }));
const [yours, anas, free3] = plans as [Plan, Plan, Plan, Plan];

async function open(page: Page, all: Plan[] = plans) {
  await page.setViewportSize({ width: 1240, height: 740 });
  await openPage(page, { label: "notebook", overview: OVERVIEW, notes: NOTES, plans: all });
  await openPlan(page, /^The big build/);
}
const row = (page: Page, at: number) => page.locator(".round-page li").nth(at);
const main = (page: Page) => page.getByRole("main");
const title = (page: Page) => main(page).getByRole("heading", { level: 1 });
const last = async (page: Page, command: string) => (await sent(page)).filter(([it]) => it === command).at(-1)?.[1];

test("a round says who is on each plan, and goes on with yours", async ({ page }) => {
  await open(page);
  await expect(page.locator(".round-page .person")).toHaveText(["You", "Ana", "Tom"]);
  await expect(row(page, 1).locator(".person .dots")).toBeVisible();
  await expect(row(page, 0).locator(".person .dots")).toHaveCount(0);
  await expect(page.locator(".round-page .next b")).toHaveText("The sea at night");
  expect(await cutOff(page)).toEqual([]);
  await page.setViewportSize({ width: 860, height: 600 });
  expect(await cutOff(page)).toEqual([]);
});

test("a plan that someone is on can be read, and not answered", async ({ page }) => {
  await open(page);
  await row(page, 1).getByRole("button").first().click();
  await expect(title(page)).toHaveText("Ana is on this one");
  await expect(main(page)).toContainText("The last answer was 3 minutes ago.");
  expect(await cutOff(page)).toEqual([]);
  await main(page).getByRole("button", { name: "Read it" }).click();
  await expect(page.locator(".answer")).toContainText("Ana is on this plan. You can read it.");
  await allSteps(page);
  await expect(page.locator(".step").first()).toBeVisible();
  await expect(page.locator(".step-tick")).toHaveCount(0);
  await goBack(page);
  for (const key of ["Enter", "w", "g"]) await page.keyboard.press(key);
  expect((await sent(page)).filter(([it]) => it === "answer_step")).toEqual([]);
  // The arrows still go through it.
  await page.keyboard.press("ArrowRight");
  await expect(title(page)).toContainText("Tell me it's done");
  expect(await cutOff(page)).toEqual([]);
});

test("Enter goes to the next free plan, and starting that locks it", async ({ page }) => {
  await open(page, [anas, free3]);
  await row(page, 0).getByRole("button").first().click();
  await expect(title(page)).toHaveText("Ana is on this one");
  await page.keyboard.press("Enter");
  await expect(top(page).locator("h1")).toHaveText("How walking looks");
  await expect(main(page)).toContainText("Starting it locks it for the others.");
  expect(await cutOff(page)).toEqual([]);
  await page.keyboard.press("Enter");
  await expect.poll(() => last(page, "start_plan")).toEqual({ project: "Lantern", name: "plan-3", from: null });
  await expect(title(page)).toContainText("Pull and build");

  await more(page, "Hand it back");
  await expect(main(page)).toContainText("Starting it locks it for the others.");
  await page.getByRole("button", { name: "More", exact: true }).click();
  await expect(page.getByRole("button", { name: "Hand it back" })).toBeHidden();
});

test("you can take over a plan that somebody left", async ({ page }) => {
  await open(page);
  await row(page, 1).getByRole("button").first().click();
  await main(page).getByRole("button", { name: "Take over" }).click();
  await expect(title(page)).toHaveText("Take over from Ana?");
  await expect(main(page)).toContainText("Their 2 answers stay in the plan. They see that you took over.");
  expect(await cutOff(page)).toEqual([]);
  // Enter leaves it.
  await page.keyboard.press("Enter");
  await expect(title(page)).toHaveText("Ana is on this one");
  await main(page).getByRole("button", { name: "Take over" }).click();
  await main(page).getByRole("button", { name: "Take over" }).click();
  await expect.poll(() => last(page, "start_plan")).toEqual({ project: "Lantern", name: "plan-2", from: 2 });
  await expect(page.locator(".answer .pixel").first()).toBeVisible();
});

const inBox = async (page: Page, plan: Plan, rest: Partial<typeof NOTE_BOX> = {}) => {
  await page.setViewportSize({ width: 520, height: 520 });
  await openPage(page, { label: "note", noteBox: { ...NOTE_BOX, plan, project: "Lantern", ...rest }, plans: [plan, yours] });
};

test("the small box says who is on the plan, and goes to the next free one", async ({ page }) => {
  await inBox(page, anas, { free: true });
  await expect(page.locator(".what p")).toHaveText("Ana is on this one");
  await expect(page.locator(".what small")).toContainText("2 of 5 steps done.");
  expect(await cutOff(page)).toEqual([]);
  await page.keyboard.press("Enter");
  await expect(page.locator(".now")).toContainText("Tell me it's done");
});

test("the small box says that somebody took over, or that there's no connection", async ({ page }) => {
  await inBox(page, { ...anas, held: by(1, "Bogdan", { mine: false, lost: true }) });
  await expect(page.locator(".what")).toHaveText("Bogdan took over this planYour answers are still in it.");
  await expect(page.getByRole("button", { name: /Next free plan/ })).toHaveCount(0);

  await inBox(page, free3, { offline: true });
  await expect(page.locator(".what p")).toHaveText("No connection");
  expect(await cutOff(page)).toEqual([]);
  await page.keyboard.press("Enter");
  await expect.poll(async () => (await sent(page)).some(([it]) => it === "try_again_in_box")).toBe(true);
});
