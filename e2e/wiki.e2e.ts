import { expect, type Page, test } from "@playwright/test";
import { action, page as pageOf, section } from "../src/testWiki";
import { goTo } from "./going";
import { NOTE_BOX, NOTES, OVERVIEW, PLAN, step } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const part = (what: "see" | "there", text: string, commands: string[] = []) => ({ what, text, menu: [], commands, new: false, need: null });
const steps = Array.from({ length: 12 }, (_, at) => step(`Carry sack number ${at + 1} up the stairs, past the bench and the oven`, { parts: [part("there", "", [`go mill floor ${at}`]), part("see", "Flour comes out of the spout, and Ana waves")] }));
const MILL = pageOf("mill", {
  title: "The old mill by the harbour, where Donaudampfschifffahrtsgesellschaftskapitäne buy their bread",
  kind: "Buildings, and everything else that you can go into by day",
  version: "0.5.283.1204",
  where: "Harbour, Old Street, The square with the fountain",
  isNew: true,
  about: "It turns day and night. [[ana|Ana]] looks after it, and [[the-ghost]] at night.\n\n| Sack | What it gives |\n|---|---|\n| Small | Two loaves, and a bun if you're quick about it |",
  sections: [
    section("How it goes", { what: "steps", steps: [{ name: "", about: "", steps }] }),
    section("Quick actions", {
      what: "actions",
      actions: [action("Go to it", ["go mill"]), action("Give me everything that the mill needs for a whole week of baking", ["mill fill"]), action("Start over", ["mill reset"], "Your flour will be gone. Start over?")],
    }),
    section("Leads to", { what: "leads", text: "- [[ana]]: she bakes with it" }),
  ],
  pictures: [{ file: "mill.png", words: "The mill at night, with its sails lit up" }, { file: "inside.png", words: "" }],
  links: ["ana", "the-ghost"],
});
const ANA = pageOf("ana", { title: "Ana", kind: "People", news: [{ words: "She moved to the mill", at: "1" }], deadEnd: true });
/** As many as a large game has. */
const MANY = Array.from({ length: 150 }, (_, at) => pageOf(`thing-${at}`, { title: `Thing number ${at}`, kind: `Kind ${at % 7}`, about: "Something to find. ".repeat(20) }));
const running = [{ project: "Lantern", version: "0.5.283.1204", takesYouThere: true, runsCommands: ["go", "mill"] }];

const book = () => ({
  label: "notebook" as const,
  overview: { ...OVERVIEW, running },
  notes: structuredClone(NOTES),
  plans: [{ ...PLAN, project: "Lantern", page: "mill" }],
  wiki: structuredClone([MILL, ANA, ...MANY]),
});
const ready = (page: Page) => page.evaluate(() => document.fonts.ready);
const last = async (page: Page, name: string) => (await sent(page)).filter(([command]) => command === name).at(-1)?.[1];
const box = (page: Page) => page.locator(".note");

for (const width of [900, 1100, 1240]) {
  test(`a page fits in a window ${width} wide, with its buttons in sight all the way down`, async ({ page }) => {
    await page.setViewportSize({ width, height: 700 });
    await openPage(page, book());
    await goTo(page, "Wiki");
    expect(await cutOff(page)).toEqual([]);
    await page.keyboard.press("/");
    await page.keyboard.type("old mill");
    await page.keyboard.press("Enter");
    await expect(page.getByRole("heading", { level: 1 })).toContainText("The old mill");
    await ready(page);
    expect(await cutOff(page)).toEqual([]);
    await page.locator(".wiki-page").evaluate((it) => (it.scrollTop = it.scrollHeight / 2));
    // Where it stands can be a part of a pixel off.
    for (const name of ["Go to it", "Start over"]) await expect(page.getByRole("button", { name })).toBeInViewport({ ratio: 0.99 });
    await page.getByRole("button", { name: "Start over" }).click();
    expect(await cutOff(page)).toEqual([]);
    await page.getByRole("button", { name: "Yes" }).click();
    await expect.poll(() => last(page, "run_in_app")).toEqual({ project: "Lantern", command: "mill reset", sure: true });
  });
}

test("a note gets another page, and its page shows it", async ({ page }) => {
  await openPage(page, book());
  await goTo(page, "Wiki");
  await page.locator(".page-row").and(page.getByTitle("Ana")).click();
  await expect(page.getByText("She moved to the mill")).toBeVisible();
  await page.keyboard.press("w");
  await page.keyboard.type("She walks through the wall");
  await page.keyboard.press("Enter");
  await page.locator(".page-notes").getByRole("button", { name: /through the wall/ }).click();
  await page.getByRole("button", { name: "Details" }).click();
  await page.getByRole("button", { name: /^(Change|Add labels|Do it yourself)$/ }).click();
  await page.getByRole("textbox", { name: "Find a page" }).fill("old mill");
  await page.keyboard.press("Enter");
  await expect(page.locator(".choose").getByRole("button", { name: /The old mill/ })).toHaveAttribute("aria-pressed", "true");
  expect(await last(page, "put_on_page")).toMatchObject({ name: "mill" });
  await page.keyboard.press("Escape");
  await page.locator(".labels").getByRole("button", { name: /The old mill/ }).click();
  await expect(page.locator(".page-notes")).toContainText("She walks through the wall");
});

test("the small box finds a page, and keeps its buttons in sight", async ({ page }) => {
  await page.setViewportSize({ width: 520, height: 420 });
  const wiki = { project: "Lantern", page: "", area: "Old Street" };
  await openPage(page, { ...book(), label: "note", noteBox: { ...NOTE_BOX, project: "Lantern", wiki, wikiShortcut: "Ctrl+Alt+Shift+Delete", running } });
  await expect(page.getByRole("textbox")).toBeFocused();
  await ready(page);
  expect(await cutOff(page)).toEqual([]);
  // The page that's about where you are is the first one.
  const height = (await box(page).boundingBox())?.height;
  await page.keyboard.type("number 14");
  await expect(page.locator(".page-row")).toHaveCount(12);
  expect((await box(page).boundingBox())?.height).toBe(height);
  await page.keyboard.press("Control+a");
  await page.keyboard.press("Backspace");
  await page.keyboard.press("Enter");
  await expect(box(page)).toContainText("The old mill");
  expect(await last(page, "turn_page")).toEqual({ project: "Lantern", name: "mill" });
  await expect(page.getByRole("button", { name: "3 Start over" })).toBeInViewport({ ratio: 1 });
  expect(await cutOff(page)).toEqual([]);
  await page.keyboard.press("3");
  await page.keyboard.press("y");
  await expect.poll(() => last(page, "run_in_app")).toEqual({ project: "Lantern", command: "mill reset", sure: true });
});

test("a note over the app says its page, and what you typed is still there once you've chosen another", async ({ page }) => {
  await page.setViewportSize({ width: 520, height: 420 });
  const note = { project: "The Garden of Forgotten Things", page: "mill", pageTitle: MILL.title, pagesOf: "Lantern", wikiShortcut: "Ctrl+Alt+Shift+Delete", step: "Step 12 of 13", picture: "" };
  await openPage(page, { ...book(), label: "note", noteBox: { ...NOTE_BOX, ...note } });
  await expect(page.getByRole("textbox")).toBeFocused();
  await page.keyboard.type("It squeaks");
  await ready(page);
  expect(await cutOff(page)).toEqual([]);
  await page.locator(".its-page").click();
  await expect(page.getByRole("textbox", { name: "Find a page" })).toBeFocused();
  expect(await cutOff(page)).toEqual([]);
  await page.keyboard.type("ana");
  await page.keyboard.press("Enter");
  await expect(page.locator(".its-page")).toContainText("Ana");
  await page.keyboard.type("!");
  await expect(page.getByRole("textbox", { name: "What's wrong?" })).toHaveValue("It squeaks!");
});
