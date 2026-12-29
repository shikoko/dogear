import { expect, type Page, test } from "@playwright/test";
import type { Listed } from "../src/api";
import type { Answer, Plan } from "../src/planApi";
import { minutesAgo, NOTES, OVERVIEW, PLAN, TOGETHER } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const at = (minutes: number) => new Date(minutesAgo(minutes)).toISOString();
const steps = PLAN.sections.flatMap((it) => it.steps);
const ana: Answer = { verdict: "wrong", text: "The rain is under the roof", by: 2, at: at(5), version: "0.4.12" };
const held = { number: 2, name: "Ana", mine: false, since: minutesAgo(20), last: minutesAgo(5), lost: false };
const round = (title: string, number: number, rest: Partial<Plan>): Plan => ({
  ...structuredClone(PLAN),
  title,
  name: `plan-${number}`,
  round: "The big build",
  part: { number, of: null },
  shared: true,
  ...rest,
});
const everyStep = (by: (at: number) => number) =>
  Object.fromEntries(steps.map((step, at) => [step.key, { verdict: "done" as const, by: by(at), told: true }]));
const PLANS = [
  round("Rain on the roofs", 1, { on: steps[0]!.key, before: {}, held, answers: { [steps[0]!.key]: ana } }),
  round("The sea at night", 2, { on: "", before: {}, answers: everyStep(() => 2) }),
  round("The well", 3, { on: "", before: {}, answers: everyStep((at) => (at === 0 ? 3 : 1)) }),
];

/** Lantern has a note of Ana's, and one from before she came. */
async function open(page: Page, plans: Plan[] = PLANS) {
  const notes: Listed[] = structuredClone(NOTES).filter((it) => it.project === "Lantern");
  Object.assign(notes[0]!.note, { by: 2, added: [{ text: "Only when it rains", at: at(30), by: 1 }] });
  await page.setViewportSize({ width: 1240, height: 740 });
  await page.addInitScript(() => localStorage.setItem("project", "Lantern"));
  await openPage(page, { label: "notebook", overview: OVERVIEW, notes, plans, others: { people: TOGETHER } });
}
const list = (page: Page, name: RegExp) => page.getByRole("navigation").getByRole("button", { name });
const names = (page: Page, where: string) => page.locator(`${where} .person`);

test("a note says who made it, and Same here adds you", async ({ page }) => {
  await open(page);
  await list(page, /^All/).click();
  const card = page.locator(".list .card", { hasText: "The bench blocks the door" });
  await card.click();
  await expect(card.locator(".person")).toHaveText(["Ana"]);
  await expect(names(page, ".where")).toHaveText(["Ana"]);
  await expect(page.locator(".body h2", { hasText: "Added" }).locator(".person")).toHaveText("You");
  await page.getByRole("button", { name: "Same here" }).click();
  await expect(names(page, ".where")).toHaveText(["Ana", "You"]);
  await expect(card.locator(".person")).toHaveText(["Ana", "You"]);
  expect((await sent(page)).filter(([it]) => it === "same_here").at(-1)?.[1]).toMatchObject({ project: "Lantern", saw: true });
  expect(await cutOff(page)).toEqual([]);
  await page.getByRole("button", { name: "You saw it too" }).click();
  await expect(page.getByRole("button", { name: "Same here" })).toBeVisible();

  // One from before the others came is the owner's, and nobody has to see their own note twice.
  await page.locator(".list .card", { hasText: "No sound" }).click();
  await expect(names(page, ".where")).toHaveText(["You"]);
  await expect(page.getByRole("button", { name: "Same here" })).toHaveCount(0);
});

test("an answer says who gave it, when and in which version", async ({ page }) => {
  await open(page);
  await list(page, /^The big build/).click();
  await expect(names(page, ".round-page")).toHaveText(["Ana", "Ana", "You"]);
  await expect(page.locator(".round-page .did").last()).toContainText("+1");
  await page.locator(".round-page li").first().getByRole("button").first().click();
  await page.getByRole("button", { name: "Read it" }).click();
  const said = page.locator(".said-by");
  await expect(said).toContainText(/Wrong\s*Ana\s*\d+:\d+.*, in 0\.4\.12/);
  await expect(said).toContainText("The rain is under the roof");
  expect(await cutOff(page)).toEqual([]);
});

test("what somebody else said there stays under your answer", async ({ page }) => {
  const yours: Answer = { verdict: "done", by: 1, at: at(1), version: "0.4.12", before: [ana] };
  await open(page, [round("Rain on the roofs", 1, { on: steps[0]!.key, before: {}, held: { ...held, number: 1, mine: true }, answers: { [steps[0]!.key]: yours } })]);
  await list(page, /^The big build/).click();
  await page.locator(".round-page li").first().getByRole("button").first().click();
  await expect(names(page, ".said-by")).toHaveText(["You", "Ana"]);
  await expect(page.locator(".said-by")).toContainText("The rain is under the roof");
});

test("Home says what the others are on, and whose app is older", async ({ page }) => {
  await open(page);
  const tile = page.locator(".people-tile");
  await expect(tile.locator("li")).toHaveCount(2);
  await expect(tile.locator("li").first()).toHaveText(/Ana\s*1\. Rain on the roofs\s*On 0\.4\.11, 3 commits behind/);
  await expect(tile.locator("li").last()).toHaveText(/Tom\s*Here on/);
  expect(await cutOff(page)).toEqual([]);
  for (const width of [1000, 860, 760]) {
    await page.setViewportSize({ width, height: 600 });
    expect(await cutOff(page)).toEqual([]);
  }
});
