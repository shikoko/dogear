import { expect, type Page, test } from "@playwright/test";
import type { Look } from "../src/phone/server";
import type { Listed } from "../src/api";
import type { Plan } from "../src/planApi";
import { failed, testCase } from "../src/testCases";
import { action, page as wikiPage, section } from "../src/testWiki";
import { note, NOTES, PLAN } from "./made-up";
import { cutOff } from "./stand-in";

const LONG = "The lamps come on one by one, all of them stay on while it rains, and the baker says something about the weather";
const WHOLE = "Donaudampfschifffahrtsgesellschaftskapitän";
const PICTURE = "<svg xmlns='http://www.w3.org/2000/svg' width='160' height='90'><rect width='160' height='90' fill='#445'/></svg>";

const round = { name: "Everything that changed since the last big build", about: "" };
const inRound = (at: number): Plan => ({ ...PLAN, name: `plan-${at}`, title: at % 3 ? `Lamp ${at}` : LONG, round: round.name, part: { number: at + 1, of: null } });
const oil = wikiPage("oil", {
  title: "Lamp oil",
  version: "0.4.12-nightly.20261225",
  where: "The Garden of Forgotten Things",
  isNew: true,
  sections: [
    section("", { text: `You press it. [Ana](ana) pays for ${WHOLE}, and \`go -134234.5 -185501.25 11661 pitch -12 yaw 94\` takes you there.` }),
    section("Try it", { what: "actions", actions: [action("Make it rain", ["weather rain"])] }),
    section("How it goes", { what: "steps", steps: PLAN.sections }),
  ],
});
const sale = testCase("sale", { title: LONG, state: "again", why: LONG, pages: ["oil"], text: LONG, steps: PLAN.sections[1]!.steps, results: [failed("0.4.11-nightly.20261224", "2026-12-24T10:00:00+00:00")] });
const words = { ...NOTES[2]!.note, thumbnail: "gone.jpg", by: 2, stillWrong: [{ fix: "Made the sun brighter", fixBranch: "", text: LONG }] };

const old = { name: "old.png", file: "/notes/Lantern/plans/rain.pictures/gone.png", small: "/notes/Lantern/plans/rain.pictures/gone.png", after: 0, did: "", words: "" };

/** As much as there can be, with the longest names. */
const LOOK: Look = {
  me: { number: 1, name: "Bogdan", locks: true, isOwner: true },
  projects: [{ project: "Lantern", name: `${WHOLE} and the Garden` }, { project: "Town", name: "Town" }],
  project: "Lantern",
  stamp: "one",
  people: [{ number: 1, name: "Bogdan" }, { number: 2, name: "Maximiliana-Alexandra" }],
  seen: {
    notes: [{ ...NOTES[2]!, note: words }, ...NOTES.filter((it) => it.id !== "3" && it.note.status !== "fixed"), ...Array.from({ length: 95 }, (_, at): Listed => note(`n${at}`, "check", at % 2 ? LONG : WHOLE))],
    plans: [{ ...PLAN, pictures: { [PLAN.on]: [old] } }, ...Array.from({ length: 115 }, (_, at) => inRound(at))],
    pages: [oil, ...Array.from({ length: 174 }, (_, at) => wikiPage(`p${at}`, { title: at % 3 ? `Page ${at}` : LONG, isNew: true }))],
    cases: [sale, ...Array.from({ length: 150 }, (_, at) => testCase(`c${at}`, { title: at % 3 ? `Case ${at}` : LONG, state: "again" }))],
  },
};

/** The page as the server sends it, with a stand-in for what it asks. */
async function open(page: Page, look: Look | null = LOOK) {
  await page.route("**/phone/look", (route) => (look ? route.fulfill({ json: look }) : route.fulfill({ status: 401, json: { out: true } })));
  await page.route("**/phone/do", (route) => route.fulfill({ json: { done: true } }));
  // A picture can be only on the PC: it's too old for the cloud copy, or there was no room for it.
  await page.route("**/phone/file/**", (route) => route.fulfill(route.request().url().includes("gone") ? { status: 404, json: {} } : { contentType: "image/svg+xml", body: PICTURE }));
  await page.goto("http://localhost:4175/phone/");
}

/** Something to press that a thumb can't hit, or that's outside of the screen. Words in a text are smaller. */
const tooSmall = (page: Page) =>
  page.evaluate(() =>
    [...document.querySelectorAll<HTMLElement>("button, input:not([hidden])")]
      .filter((it) => it.offsetWidth > 0 && !it.closest("p, li.word, .links"))
      .map((it) => {
        // All of a plan's row opens it.
        const isRow = getComputedStyle(it).position === "static" && getComputedStyle(it, "::after").inset === "0px";
        return { it, box: ((isRow && it.closest("li")) || it).getBoundingClientRect() };
      })
      .filter(({ box }) => box.height < 36 || box.left < 0 || box.right > window.innerWidth + 1)
      .map(({ it, box }) => `${it.textContent || it.getAttribute("aria-label")}: ${Math.round(box.width)} x ${Math.round(box.height)}`),
  );

/** Pictures that couldn't be read. An iPhone shows a question mark for those. */
const broken = (page: Page) =>
  page.evaluate(async () => {
    const shown = [...document.images].filter((it) => it.getBoundingClientRect().top < window.innerHeight);
    await Promise.all(shown.map((it) => it.decode().catch(() => {})));
    return [...document.images].filter((it) => it.complete && it.naturalWidth === 0).map((it) => new URL(it.src).pathname);
  });

/** What an iPhone without a button has at the top and at the bottom. */
const EDGES = { top: 59, bottom: 34 };

/** Words and buttons under the line at the bottom of an iPhone, with everything scrolled to its end. */
const underTheLine = (page: Page) =>
  page.evaluate((bottom) => {
    const all = [...document.querySelectorAll<HTMLElement>(".phone *")];
    const scrolled = all.filter((it) => it.scrollHeight > it.clientHeight + 1 && getComputedStyle(it).overflowY === "auto");
    const before = scrolled.map((it) => it.scrollTop);
    for (const it of scrolled) it.scrollTop = it.scrollHeight;
    const under = all
      .filter((it) => it.matches("button, input, textarea") || [...it.childNodes].some((has) => has.nodeType === Node.TEXT_NODE && has.textContent?.trim()))
      .filter((it) => it.offsetWidth > 0 && it.getBoundingClientRect().bottom > window.innerHeight - bottom + 1)
      .map((it) => `${it.textContent?.slice(0, 40)}: ${Math.round(window.innerHeight - it.getBoundingClientRect().bottom)}`);
    scrolled.forEach((it, at) => (it.scrollTop = before[at] ?? 0));
    return under;
  }, EDGES.bottom);

for (const [name, viewport] of Object.entries({ "a small iPhone": { width: 375, height: 667 }, "a big iPhone": { width: 440, height: 956 } })) {
  test.describe(name, () => {
    test.use({ viewport, isMobile: true, hasTouch: true });
    const hasLine = viewport.height > 667;
    test.beforeEach(async ({ page }) => {
      if (!hasLine) return;
      const chromium = await page.context().newCDPSession(page);
      await chromium.send("Emulation.setSafeAreaInsetsOverride", { insets: EDGES });
    });
    const fits = async (page: Page) => {
      const where = await page.locator("h1, .go-back").allTextContents();
      expect.soft(await cutOff(page), where.join()).toEqual([]);
      expect.soft(await tooSmall(page), where.join()).toEqual([]);
      await expect.soft.poll(() => broken(page), where.join()).toEqual([]);
      if (hasLine) expect.soft(await underTheLine(page), where.join()).toEqual([]);
    };
    const press = (page: Page, what: string | RegExp) => page.getByRole("button", { name: what }).first().click();
    const go = (page: Page, place: string) => page.getByRole("navigation").getByRole("button", { name: place }).click();

    test("every screen fits, with very much in it", async ({ page }) => {
      await open(page);
      await expect(page.getByRole("heading", { name: "Too dark by the well" })).toBeVisible();
      await fits(page);
      await press(page, /^Check \d+ notes/);
      await fits(page);
      await press(page, "Details");
      await fits(page);
      await press(page, "Still wrong");
      await fits(page);
      await press(page, "Cancel");
      await press(page, "Fixed");
      await expect(page.getByRole("button", { name: "Undo" })).toBeVisible();
      await fits(page);
      await press(page, "Notes");
      await fits(page);
      await press(page, "New note");
      await fits(page);
      await page.locator("input[type=file]").setInputFiles({ name: "lamp.svg", mimeType: "image/svg+xml", buffer: Buffer.from(PICTURE) });
      await expect(page.getByRole("button", { name: "Remove the picture" })).toBeVisible();
      await fits(page);
      await press(page, "Notes");
      await go(page, "Plans");
      await fits(page);
      await press(page, /Rainy evenings/);
      await fits(page);
      await press(page, "Test plans");
      await press(page, /Everything that changed/);
      await fits(page);
      await press(page, /^1 The lamps/);
      await fits(page);
      await press(page, "The round");
      await press(page, "Test plans");
      await go(page, "Wiki");
      await fits(page);
      await press(page, /Lamp oil/);
      // What goes somewhere or runs something is only on the PC.
      await expect(page.getByText("Make it rain")).toHaveCount(0);
      await fits(page);
      await press(page, "Wiki");
      await go(page, "Cases");
      await fits(page);
      await press(page, /^The lamps come on/);
      await fits(page);
      await press(page, "Test cases");
      await go(page, "Home");
      await press(page, "This iPhone");
      await fits(page);
    });

    test("you can read a whole note, and answer it from anywhere in it", async ({ page }) => {
      await open(page);
      await press(page, /^Check \d+ notes/);
      const isSeen = (what: string) => page.getByRole("button", { name: what }).evaluate((it) => it.getBoundingClientRect().bottom <= window.innerHeight);
      expect(await isSeen("Fixed")).toBe(true);
      const details = page.getByRole("button", { name: "Details" });
      await page.locator(".one-note").evaluate((it) => it.scrollTo(0, it.scrollHeight));
      const [its, answers] = [await details.boundingBox(), await page.locator(".answer").boundingBox()];
      expect(its!.y + its!.height).toBeLessThanOrEqual(answers!.y + 1);
      expect(await isSeen("Still wrong")).toBe(true);
    });

    test("whoever isn't in sees that it's private", async ({ page }) => {
      await open(page, null);
      await expect(page.getByRole("heading", { name: "This Dogear is private" })).toBeVisible();
      await fits(page);
    });
  });
}
