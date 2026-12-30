import { readFileSync } from "node:fs";
import { expect, type Page, test } from "@playwright/test";
import type { Film } from "../src/filmApi";
import type { Speaking } from "../src/speechApi";
import { NOTES, OVERVIEW, PLAN } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

/** 24 pictures of 160 by 90, one second long. In picture n a white bar is 6 n wide, from the left or from the right. */
const file = (name: string) => `data:video/webm;base64,${readFileSync(new URL(name, import.meta.url)).toString("base64")}`;
const files = { "1.webm": file("film-1.webm"), "2.webm": file("film-2.webm") };

const film = (title: string, versions: number, rightAt = ""): Film => ({
  project: "Lantern",
  name: title.toLowerCase().replaceAll(" ", "-"),
  folder: `C:\\Users\\you\\Dogear\\Lantern\\films\\${title}`,
  title,
  unreadable: "",
  versions: ["1.webm", "2.webm"].slice(0, versions).map((name, at) => ({
    file: name,
    at: "2026-12-28T20:00:00+00:00",
    look: at ? "The paws stay on the ground now. Is the landing right?" : "Do the paws stay on the ground?",
    frame: 1 / 24,
    rightAt,
  })),
});

const page1 = (versions: number) => ({
  label: "notebook" as const,
  overview: OVERVIEW,
  notes: structuredClone(NOTES),
  plans: [PLAN],
  films: [film("The dog jumps", versions), film("Rain on the roof", 1), film("The gate opens", 1, "2026-12-28T20:00:00+00:00")],
  files,
});
const DOG = { project: "Lantern", name: "the-dog-jumps", version: 1 };
const last = async (page: Page, name: string) => (await sent(page)).filter(([command]) => command === name).at(-1)?.[1];
const where = (page: Page) => page.getByRole("status").filter({ hasText: "frame" });

const SPEAKS: Speaking = { stage: "on", supported: true, percent: 0, size: 1, microphone: "", problem: "" };

/** What sticks out of the part under the film, or lies over what's beside it. */
const outside = (page: Page) =>
  page.locator(".film-under").evaluate((under) => {
    const { right } = under.getBoundingClientRect();
    const rows = [under.querySelectorAll(".film-controls :is(button, output)"), under.querySelectorAll(".actions button")];
    const isOver = (it: Element, at: number, row: NodeListOf<Element>) => {
      const next = row[at + 1]?.getBoundingClientRect();
      const end = next?.width ? next.left : right - 12;
      return it.getBoundingClientRect().right > end + 1;
    };
    return rows.flatMap((row) => [...row].filter((it, at) => isOver(it, at, row)).map((it) => it.textContent));
  });
/** What's drawn on the film, or on the one on this side. */
const marks = (page: Page, side = 0) => page.locator(".film-side").nth(side).locator("svg.marks > *");

async function openFilm(page: Page, versions = 1, more: Partial<Parameters<typeof openPage>[1]> = {}) {
  await openPage(page, { ...page1(versions), ...more });
  await page.getByRole("navigation").getByRole("button", { name: /^The dog jumps/ }).click();
  await page.waitForFunction(() => [...document.querySelectorAll("video")].every((it) => it.readyState >= 2 && it.duration > 0));
}

async function press(page: Page, key: string, times: number) {
  for (let count = 0; count < times; count++) await page.keyboard.press(key);
}

/** How wide the bar is in the picture that the app was given last, and on which side. */
const kept = (page: Page) =>
  page.evaluate(async () => {
    const all = (window as unknown as { sent: [string, unknown][] }).sent.filter(([command]) => command === "keep_film_frame");
    const picture = await createImageBitmap(new Blob([all.at(-1)?.[1] as Uint8Array<ArrayBuffer>]));
    const paper = Object.assign(document.createElement("canvas"), { width: picture.width, height: picture.height }).getContext("2d")!;
    paper.drawImage(picture, 0, 0);
    const row = [...paper.getImageData(0, 45, picture.width, 1).data].filter((_, at) => at % 4 === 0);
    return { size: [picture.width, picture.height], bar: Math.round(row.filter((it) => it > 128).length / 6), left: (row[2] ?? 0) > 128 };
  });

async function draw(page: Page, side: number, from: [number, number], to: [number, number]) {
  const box = (await page.getByTestId("canvas").nth(side).boundingBox())!;
  const at = ([x, y]: [number, number]) => [box.x + box.width * x, box.y + box.height * y] as const;
  await page.mouse.move(...at(from));
  await page.mouse.down();
  await page.mouse.move(...at(to), { steps: 3 });
  await page.mouse.up();
}

test("a film plays, and goes one frame at a time", async ({ page }) => {
  await openFilm(page);
  await expect(page.getByText("Do the paws stay on the ground?")).toBeVisible();
  await expect(where(page)).toContainText("frame 1 of 24");
  await press(page, "ArrowRight", 12);
  await expect(where(page)).toHaveText("0.50 sframe 13 of 24");
  await press(page, "ArrowLeft", 2);
  await expect(where(page)).toContainText("frame 11 of 24");
  await press(page, "ArrowRight", 30);
  await expect(where(page)).toContainText("frame 24 of 24");
  // Slowed down, and over and over, as long as you don't say otherwise.
  await page.getByRole("button", { name: "½×" }).click();
  expect(await page.locator("video").evaluate((it: HTMLVideoElement) => it.playbackRate)).toBe(0.5);
  await page.getByRole("button", { name: "Play", exact: true }).click();
  await expect(where(page)).not.toContainText("frame 24 of 24");
  await expect(page.getByRole("button", { name: "Pause", exact: true })).toBeVisible();
  await page.keyboard.press("l");
  await page.getByRole("button", { name: "1×", exact: true }).click();
  await expect(page.getByRole("button", { name: "Play", exact: true })).toBeVisible();
  await expect(where(page)).toContainText("frame 24 of 24");
});

test("you say how loud it is, and the next film is as loud", async ({ page }) => {
  await openFilm(page);
  const loud = () => page.locator("video").evaluate((it: HTMLVideoElement) => Number(it.volume.toFixed(2)));
  const line = page.getByRole("slider", { name: "How loud it is" });
  expect(await loud()).toBe(1);
  // In a narrow window the line is there while you're at the sound, also when you drag past its end.
  for (const width of [1440, 1100]) {
    await page.setViewportSize({ width, height: 760 });
    await page.getByRole("button", { name: "Turn the sound off" }).hover();
    const box = (await line.boundingBox())!;
    await page.mouse.move(box.x + box.width - 2, box.y + 10);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width / 2, box.y + 10, { steps: 3 });
    expect(await loud()).toBeCloseTo(0.5, 1);
    await page.mouse.move(box.x - 60, box.y + 40, { steps: 3 });
    await expect(line).toBeVisible();
    expect(await loud()).toBe(0);
    await page.mouse.move(box.x + box.width / 4, box.y + 10, { steps: 3 });
    await page.mouse.up();
    expect(await loud()).toBeCloseTo(0.25, 1);
  }
  const quiet = await loud();
  await page.keyboard.press("m");
  expect(await loud()).toBe(0);
  await page.getByRole("button", { name: "Turn the sound on" }).click();
  expect(await loud()).toBe(quiet);
  await line.focus();
  await page.keyboard.press("ArrowUp");
  expect(await loud()).toBeCloseTo(quiet + 0.1, 2);
  // Another film, and the arrows still go one frame on.
  await page.getByRole("navigation").getByRole("button", { name: /^Rain on the roof/ }).click();
  await expect.poll(loud).toBeCloseTo(quiet + 0.1, 2);
  await page.keyboard.press("ArrowRight");
  await expect(where(page)).toContainText("frame 2 of 24");
});

test("a button under your words has room around them", async ({ page }) => {
  await openFilm(page, 1, { others: { speaking: SPEAKS } });
  await page.keyboard.press("w");
  await page.keyboard.type("Too fast");
  for (const name of ["Save", "Cancel", "Hold Tab to talk"]) {
    const button = page.locator(".film-note").getByRole("button", { name });
    await button.hover();
    const [left, right] = await button.evaluate((it) => {
      const words = document.createRange();
      words.selectNodeContents(it);
      const [inside, all] = [words.getBoundingClientRect(), it.getBoundingClientRect()];
      return [inside.left - all.left, all.right - inside.right];
    });
    expect(Math.min(left!, right!)).toBeGreaterThanOrEqual(9);
  }
});

test("you can say a note on a film", async ({ page }) => {
  await openFilm(page, 1, { said: "The paws slide.", others: { speaking: SPEAKS } });
  await page.keyboard.press("w");
  await expect(page.getByRole("button", { name: "Hold Tab to talk" })).toBeVisible();
  for (const width of [760, 1100, 1440]) {
    await page.setViewportSize({ width, height: 760 });
    await expect(page.getByRole("textbox")).toBeInViewport({ ratio: 1 });
    expect(await cutOff(page)).toEqual([]);
  }
  await page.keyboard.down("Tab");
  await expect(page.getByRole("img", { name: "Listening" })).toBeInViewport({ ratio: 1 });
  expect(await cutOff(page)).toEqual([]);
  if (process.env.LOOK) await page.screenshot({ path: `${process.env.LOOK}/talking.png` });
  await page.waitForTimeout(500);
  // Enter while you talk saves it once the words are there.
  await page.keyboard.press("Enter");
  await expect(page.locator(".film-notes")).toContainText("The paws slide.");
  expect(await last(page, "note_on_film")).toMatchObject({ text: "The paws slide." });
});

test("a note has the moment, its picture and what you drew", async ({ page }) => {
  await openFilm(page);
  await press(page, "ArrowRight", 9);
  await expect(where(page)).toContainText("frame 10 of 24");
  await draw(page, 0, [0.2, 0.3], [0.5, 0.7]);
  await expect(page.getByText("At 0.38 s, frame 10")).toBeVisible();
  await page.keyboard.type("The paws slide");
  await page.keyboard.press("Enter");
  // Pressed twice, it doesn't also say that you're through with the film.
  await page.keyboard.press("Enter");
  await expect(page.locator(".film-notes")).toContainText("The paws slide");
  expect(await kept(page)).toEqual({ size: [160, 90], bar: 10, left: true });
  expect(await last(page, "note_on_film")).toMatchObject({
    name: "the-dog-jumps",
    moment: { version: 1, frame: 10 },
    text: "The paws slide",
    marks: [{ shape: "circle" }],
    picture: true,
  });
  expect(await last(page, "answer_film")).toBeUndefined();

  // Its card goes to the moment, with what you drew, and to the note itself. That goes back to the film.
  await press(page, "ArrowRight", 5);
  await expect(marks(page)).toHaveCount(0);
  await page.locator(".film-notes .card").click();
  await expect(where(page)).toContainText("frame 10 of 24");
  await expect(marks(page)).not.toHaveCount(0);
  await page.getByRole("button", { name: "Open the note" }).click();
  await expect(page.locator(".open")).toContainText("The paws slide");
  await page.getByRole("button", { name: "The dog jumps, version 1, at 0.38 s" }).click();
  await expect(where(page)).toContainText("frame 10 of 24");
  await expect(marks(page)).not.toHaveCount(0);
});

test("Escape leaves the note, and the words of one that fails stay", async ({ page }) => {
  await openPage(page, { ...page1(1), fails: { note_on_film: "The disk is full." } });
  await page.getByRole("navigation").getByRole("button", { name: /^The dog jumps/ }).click();
  await page.keyboard.press("w");
  await page.keyboard.type("Too fast");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("alert")).toHaveText("The disk is full.");
  await expect(page.getByLabel("What's wrong?")).toHaveValue("Too fast");
  await page.keyboard.press("Escape");
  await expect(page.getByRole("button", { name: "Add a note" })).toBeVisible();
});

test("a film looks right, and the next one comes", async ({ page }) => {
  await openFilm(page);
  const right = page.getByRole("button", { name: "Looks right" });
  await page.keyboard.press("Enter");
  await expect(right).toHaveAttribute("aria-pressed", "true");
  expect(await last(page, "answer_film")).toEqual({ ...DOG, answer: "right" });
  await page.getByRole("button", { name: "Undo" }).click();
  await expect(right).not.toHaveAttribute("aria-pressed");
  await right.click();
  await page.getByRole("button", { name: /Next film/ }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Rain on the roof");
  await expect(page.getByRole("navigation")).toContainText("Finished");
  await page.getByRole("button", { name: "Move to the Recycle Bin" }).click();
  await expect(page.locator(".home")).toBeVisible();
  await expect(page.getByRole("navigation")).not.toContainText("Rain on the roof");
});

test("you make notes on a film, and then you're through with it", async ({ page }) => {
  await openFilm(page);
  const wrong = page.getByRole("button", { name: "Needs changes" });
  const row = page.getByRole("navigation").getByRole("button", { name: /^The dog jumps/ });
  for (const words of ["The paws slide", "The tail is stiff"]) {
    await page.getByRole("button", { name: "Add a note" }).click();
    await page.keyboard.type(words);
    await page.keyboard.press("Enter");
    await expect(page.locator(".film-notes")).toContainText(words);
  }
  await expect(row).toContainText("2");
  expect(await last(page, "answer_film")).toBeUndefined();
  // With notes on it, Enter says that it needs changes.
  await expect(wrong).toContainText("Enter");
  await page.waitForTimeout(500);
  await page.keyboard.press("Enter");
  await expect(wrong).toHaveAttribute("aria-pressed", "true");
  expect(await last(page, "answer_film")).toEqual({ ...DOG, answer: "wrong" });
  await page.keyboard.press("Control+z");
  await expect(wrong).not.toHaveAttribute("aria-pressed");
  expect(await last(page, "answer_film")).toEqual({ ...DOG, answer: null });
  await wrong.click();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Rain on the roof");
  await expect(row).toBeHidden();
  await page.getByRole("button", { name: /^Finished 2/ }).click();
  await expect(row.getByTitle("Needs changes")).toBeVisible();
});

test("what needs changes is asked first, if you haven't said it", async ({ page }) => {
  await openFilm(page);
  const wrong = page.getByRole("button", { name: "Needs changes" });
  await wrong.click();
  await page.keyboard.press("Escape");
  await expect(wrong).not.toHaveAttribute("aria-pressed");
  await wrong.click();
  await page.keyboard.type("Too fast");
  await page.getByRole("button", { name: "Save and finish" }).click();
  await expect(wrong).toHaveAttribute("aria-pressed", "true");
  expect(await last(page, "note_on_film")).toMatchObject({ text: "Too fast" });
  expect(await last(page, "answer_film")).toEqual({ ...DOG, answer: "wrong" });
  // You can still change your mind.
  await page.getByRole("button", { name: "Looks right" }).click();
  await expect(wrong).toHaveAttribute("aria-pressed", "false");
  expect(await last(page, "answer_film")).toEqual({ ...DOG, answer: "right" });
});

test("what you noted on an older version isn't asked again", async ({ page }) => {
  await openFilm(page, 2);
  const [needs, first] = ["Needs changes", "1"].map((name) => page.getByRole("button", { name, exact: true }));
  await first!.click();
  await page.keyboard.press("w");
  await page.keyboard.type("The paws slide");
  await page.keyboard.press("Enter");
  await expect(page.locator(".film-notes")).toContainText("The paws slide");
  await page.getByRole("button", { name: "2", exact: true }).click();
  // Enter still says that the newer one looks right, as nothing is wrong with it so far.
  await expect(page.getByRole("button", { name: "Looks right" })).toContainText("Enter");
  await needs!.click();
  await expect(needs!).toHaveAttribute("aria-pressed", "true");
  expect(await last(page, "answer_film")).toEqual({ ...DOG, version: 2, answer: "wrong" });
});

test("two versions play side by side, and a note is about the one you draw on", async ({ page }) => {
  await openFilm(page, 2);
  await expect(page.getByText("Is the landing right?")).toBeVisible();
  await page.getByRole("button", { name: "Side by side" }).click();
  await expect(page.locator("video")).toHaveCount(2);
  await press(page, "ArrowRight", 7);
  await expect(where(page)).toContainText("frame 8 of 24");
  const times = () => page.locator("video").evaluateAll((all) => all.map((it) => (it as HTMLVideoElement).currentTime.toFixed(2)));
  await expect.poll(times).toEqual(["0.31", "0.31"]);
  await draw(page, 0, [0.3, 0.3], [0.6, 0.6]);
  await expect(page.getByText("Version 1 at 0.29 s, frame 8")).toBeVisible();
  await page.keyboard.type("It slid here");
  await page.keyboard.press("Enter");
  await expect(page.getByText("Your notes on version 1")).toBeVisible();
  expect(await kept(page)).toEqual({ size: [160, 90], bar: 8, left: true });
  expect(await last(page, "note_on_film")).toMatchObject({ moment: { version: 1, frame: 8 } });

  // A note on the older version brings it back beside the newer one.
  await page.getByRole("button", { name: "Side by side" }).click();
  await expect(page.locator("video")).toHaveCount(1);
  await page.locator(".film-notes .card").click();
  await expect(page.locator("video")).toHaveCount(2);
  await expect(marks(page, 0)).not.toHaveCount(0);
  await expect(marks(page, 1)).toHaveCount(0);
});

test("Home shows the film you haven't seen yet", async ({ page }) => {
  await openPage(page, page1(1));
  await expect(page.locator(".film-tile")).toContainText("The dog jumps");
  await page.locator(".film-tile").getByRole("button", { name: "See it" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("The dog jumps");
  await openPage(page, { ...page1(1), notes: [] });
  await page.getByRole("button", { name: "See the film" }).click();
  await expect(page.getByText("Do the paws stay on the ground?")).toBeVisible();
});

for (const size of [
  { width: 1440, height: 860 },
  { width: 1100, height: 740 },
  { width: 1240, height: 740 },
  { width: 1080, height: 700 },
  { width: 1000, height: 700 },
  { width: 760, height: 480 },
]) {
  test(`everything fits at ${size.width} by ${size.height}`, async ({ page }) => {
    await page.setViewportSize(size);
    await openPage(page, page1(2));
    expect(await cutOff(page)).toEqual([]);
    await openFilm(page, 2);
    expect([await cutOff(page), await outside(page)]).toEqual([[], []]);
    await page.keyboard.press("Enter");
    await expect(page.getByRole("button", { name: "Next film" })).toBeVisible();
    expect([await cutOff(page), await outside(page)]).toEqual([[], []]);
    await page.keyboard.press("w");
    expect(await cutOff(page)).toEqual([]);
    await page.keyboard.type("Too fast");
    await page.keyboard.press("Enter");
    await page.getByRole("button", { name: "Needs changes" }).click();
    await expect(page.getByRole("button", { name: "Needs changes", pressed: true })).toBeVisible();
    expect([await cutOff(page), await outside(page)]).toEqual([[], []]);
    await page.keyboard.press("Control+z");
    await expect(page.getByRole("button", { name: "Undo" })).toBeHidden();
    expect([await cutOff(page), await outside(page)]).toEqual([[], []]);
    await page.getByRole("button", { name: "Side by side" }).click();
    expect([await cutOff(page), await outside(page)]).toEqual([[], []]);
  });
}
