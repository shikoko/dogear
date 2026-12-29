import { expect, type Page, test } from "@playwright/test";
import type { Answer, Other, Plan } from "../src/planApi";
import { NOTE_BOX, NOTES, OVERVIEW, PLAN, step, TOGETHER } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const ABOUT = "You have a new walk and a new run. Tell me whether they look right, and what you'd change.";
/** Bogdan's side of a plan that everyone tests. */
const WALK: Plan = {
  ...structuredClone(PLAN),
  title: "How walking looks",
  sections: [
    { name: "", about: ABOUT, steps: [] },
    { name: "The walk", about: "", steps: [step("The walk looks natural"), step("The arms swing"), step("The feet stay on the ground")] },
    { name: "The run", about: "", steps: [step("The run is fast enough"), step("What would you change?", { kind: "ask" })] },
  ],
  on: "the walk looks natural",
  before: {},
  begun: false,
  shared: true,
};
const KEYS = WALK.sections.flatMap((section) => section.steps).map((it) => it.key);
const said = (by: number, verdict: Answer["verdict"], text = ""): Answer => ({ verdict, text, by, at: "2026-12-29T01:00:00+00:00", version: "0.4.12" });
/** Everything done but for what's in `but`. */
const all = (by: number, but: Record<string, Answer> = {}) => Object.fromEntries(KEYS.map((key) => [key, but[key] ?? said(by, "done")]));
const other = (number: number, name: string, answers: Record<string, Answer>): Other => ({
  number, name, answers, left: KEYS.length - Object.keys(answers).length, of: KEYS.length, asked: true,
});
const [LOOKS = "", , , FAST = ""] = KEYS;
const everyone = (answers: Record<string, Answer>, others: Other[], apart: string[] = []): Plan => ({
  ...WALK, answers, begun: true, on: "", testers: { who: "everyone" }, each: { others, asked: true, apart, chosen: {} },
});
const APART = everyone(
  all(1, { [LOOKS]: said(1, "done", "The arms swing well now."), [FAST]: said(1, "wrong", "Still too slow to catch the ferry.") }),
  [
    other(2, "Ana", all(2, { [LOOKS]: said(2, "wrong", "The feet slide a little on the stairs."), [FAST]: said(2, "done", "Feels right to me.") })),
    other(3, "Tom", all(3, { [LOOKS]: said(3, "wrong", "The feet slide when you stop."), [FAST]: said(3, "done", "Good.") })),
  ],
  [LOOKS, FAST],
);

async function open(page: Page, plan: Plan, width = 1240) {
  await page.setViewportSize({ width, height: 740 });
  await openPage(page, { label: "notebook", overview: OVERVIEW, notes: NOTES, plans: [plan], others: { people: TOGETHER } });
  await page.getByRole("navigation").getByRole("button", { name: /How walking looks/ }).click();
}
const title = (page: Page) => page.getByRole("main").getByRole("heading", { level: 1 });

test("you choose who tests a plan on its first page", async ({ page }) => {
  await open(page, WALK);
  const tile = page.locator(".panel", { hasText: "Who tests it" });
  const chip = (name: string) => tile.getByRole("button", { name, exact: true });
  await expect(chip("Anyone")).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByText("Starting it locks it for the others.")).toBeVisible();
  await chip("Ana").click();
  await expect(tile.getByText("Anyone can still start it.")).toBeVisible();
  await chip("Everyone").click();
  await expect(chip("Everyone")).toHaveAttribute("aria-pressed", "true");
  await expect(tile.getByText("It doesn't lock. Each of you says what you think.")).toBeVisible();
  await expect(page.getByText("Starting it locks it for the others.")).toHaveCount(0);
  expect((await sent(page)).filter(([it]) => it === "set_testers").map(([, it]) => (it as { testers: string }).testers)).toEqual(["2", "everyone"]);
  for (const width of [1240, 900]) {
    await page.setViewportSize({ width, height: 740 });
    expect(await cutOff(page)).toEqual([]);
  }
});

test("where you don't agree, you choose which answer counts", async ({ page }) => {
  await open(page, APART);
  await expect(title(page)).toHaveText("You don't all agree on 2 steps");
  await expect(page.getByText("You agree on the other 3.")).toBeVisible();
  const looks = page.getByRole("region", { name: "The walk looks natural" });
  await expect(looks.locator(".says")).toHaveText([/Done\s*You/, /Wrong\s*Ana/, /Wrong\s*Tom/]);
  await looks.getByRole("button").nth(1).click();
  await expect(looks.getByRole("button", { name: "This one counts" })).toHaveCount(1);
  await expect(page.locator(".settle .far")).toHaveText("1 of 2");
  for (const width of [1240, 900]) {
    await page.setViewportSize({ width, height: 740 });
    expect(await cutOff(page)).toEqual([]);
  }
  await page.getByRole("region", { name: "The run is fast enough" }).getByRole("button").first().click();
  // It stays until you go on, so you can still change it.
  await expect(title(page)).toHaveText("You don't all agree on 2 steps");
  await page.keyboard.press("Enter");
  await expect(title(page)).toHaveText("That's the whole plan");
  await page.getByRole("button", { name: "See what you chose" }).click();
  await expect(page.getByRole("button", { name: "This one counts" })).toHaveCount(2);
  const chosen = (await sent(page)).filter(([it]) => it === "choose_answer").map(([, it]) => it);
  expect(chosen).toEqual([{ key: LOOKS, person: 2 }, { key: FAST, person: 1 }].map((it) => expect.objectContaining(it) as unknown));
});

test("your end says who isn't finished", async ({ page }) => {
  const others = [other(2, "Ana", { [LOOKS]: said(2, "wrong", "The feet slide.") }), other(3, "Tom", {})];
  await open(page, everyone(all(1), others));
  await expect(title(page)).toHaveText("You're done with this one");
  await expect(page.getByText("Ana has 4 steps left, and Tom hasn't started.")).toBeVisible();
  expect(await cutOff(page)).toEqual([]);
  // What they say is under what you say.
  await page.keyboard.press("ArrowLeft");
  await expect(title(page)).toHaveText("What would you change?");
  await page.getByRole("button", { name: "Done: The walk looks natural" }).click();
  await expect(title(page)).toHaveText("The walk looks natural");
  await expect(page.locator(".said-by")).toContainText("The feet slide.");
});

test("the small box says who isn't finished", async ({ page }) => {
  const plan = everyone(all(1), [other(2, "Ana", {}), other(3, "Tom", all(3))]);
  await page.setViewportSize({ width: 520, height: 300 });
  await openPage(page, { label: "note", noteBox: { ...NOTE_BOX, plan }, plans: [plan], others: { people: TOGETHER } });
  await expect(page.getByText("You're done with this one")).toBeVisible();
  await expect(page.getByText("Ana hasn't started.")).toBeVisible();
  expect(await cutOff(page)).toEqual([]);
});
