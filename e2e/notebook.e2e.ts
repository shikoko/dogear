import { expect, type Page, test } from "@playwright/test";
import type { Mark } from "../src/lib/marks";
import { goBack, goTo, inMenu, menu, more, openNote, rows, tab } from "./going";
import { CLOUD, CONNECTION, FIXED, NOTES, NOTE_BOX, OVERVIEW, PLAN } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const notebook = { label: "notebook" as const, overview: OVERVIEW, notes: NOTES };
const commands = async (page: Page) => (await sent(page)).map(([command]) => command);

test("a note goes to Claude, comes back, and is closed", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await openPage(page, notebook);
  await openNote(page, "New", "The bench blocks the door");
  await page.getByRole("button", { name: "Copy for Claude" }).click();
  await expect.poll(() => commands(page)).toContain("given_to_claude");
  expect(await page.evaluate(() => navigator.clipboard.readText())).toContain("The bench blocks the door");

  await openNote(page, "Check this", "Too dark by the well");
  await page.getByRole("button", { name: "Fixed", exact: true }).click();
  await expect.poll(async () => (await sent(page)).find(([command]) => command === "close_note")?.[1]).toMatchObject({ id: "3" });
});

test("a note is changed and added to, and Claude has to get it again", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await openPage(page, notebook);
  await openNote(page, "With Claude", "can't be selected");
  await more(page, "Change what you said");
  expect(await cutOff(page)).toEqual([]);
  await page.keyboard.type(" from the list");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(/can't be selected from the list$/);
  await more(page, "Add to this note");
  await page.keyboard.type("Only after loading a save");
  await page.keyboard.press("Enter");
  await expect(page.getByText("Claude hasn't read your change yet.")).toBeVisible();
  expect(await cutOff(page)).toEqual([]);
  await page.getByRole("button", { name: "Copy again" }).click();
  await expect(page.getByText("Copied. Paste it to Claude.")).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toContain('Added later: "Only after loading a save"');
});

test("a round of checking ends on the answers, and one can be changed", async ({ page }) => {
  await openPage(page, notebook);
  await page.getByRole("button", { name: "Check 2 notes" }).click();
  await page.keyboard.press("f");
  await expect(page.getByText(/^Update first: the fix is in/)).toBeVisible();
  expect(await cutOff(page)).toEqual([]);
  await page.keyboard.press("f");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("2 fixed");
  expect(await cutOff(page)).toEqual([]);
  await page.getByRole("list").getByRole("button", { name: /Too dark by the well/ }).click();
  await page.getByRole("button", { name: "Undo" }).click();
  await expect.poll(() => commands(page)).toContain("check_again");
});

for (const [width, height] of [[760, 480], [1100, 740]] as const) {
  test(`a project is chosen and named at ${width} x ${height}`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    await openPage(page, notebook);
    await goTo(page, "Notes");
    await menu(page).getByRole("button", { name: "All projects" }).click();
    expect(await cutOff(page)).toEqual([]);
    await menu(page).getByRole("button", { name: /^The Garden of Forgotten Things/ }).click();
    await expect(inMenu(page, "Notes")).toHaveAttribute("aria-pressed", "true");
    // Which project it's from doesn't have to be said now.
    await expect(rows(page)).toHaveCount(2);
    await expect(rows(page, "The Garden of Forgotten Things")).toHaveCount(0);
    expect(await cutOff(page)).toEqual([]);
    await menu(page).getByRole("button", { name: /^The Garden of Forgotten Things/ }).click();
    await menu(page).getByRole("button", { name: "Name this project" }).click();
    await expect(menu(page).getByRole("textbox")).toBeFocused();
    await page.keyboard.type("The Garden");
    await page.keyboard.press("Enter");
    await expect.poll(() => sent(page)).toContainEqual(["name_project", { project: "The Garden of Forgotten Things", name: "The Garden" }]);
    await expect(menu(page).getByRole("textbox")).toBeHidden();
  });
}

for (const [width, height, fixed] of [[760, 480, []], [1100, 740, []], [760, 480, FIXED]] as const) {
  const none = fixed.length > 0 ? "No notes now" : "No notes yet";
  test(`the pages with nothing on them fit at ${width} x ${height}${fixed.length > 0 ? ", with all of it fixed" : ""}`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    await openPage(page, { ...notebook, notes: [], fixed: [...fixed] });
    for (const [name, title] of Object.entries({ Home: none, Statistics: fixed.length > 0 ? "Statistics" : "Nothing fixed yet", Notes: none })) {
      await goTo(page, name);
      await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);
      expect(await cutOff(page)).toEqual([]);
    }
  });
}

for (const [width, height] of [[760, 480], [1100, 740]] as const) {
  test(`the pages of the notes with nothing on them fit at ${width} x ${height}`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    const titles = { "Check this": "Nothing to check", "With Claude": "Claude has no notes", New: "No new notes", Fixed: "Nothing fixed yet" };
    for (const [name, title] of Object.entries(titles)) {
      // There's a note, and it's on another page.
      await openPage(page, { ...notebook, notes: NOTES.filter((it) => it.note.status === (name === "New" ? "check" : "new")).slice(0, 1) });
      await goTo(page, "Notes");
      await tab(page, name).click();
      await expect(page.locator(".empty h2")).toHaveText(title);
      expect(await cutOff(page)).toEqual([]);
      const over = await page.getByRole("main").evaluate((it) => [it.scrollHeight - it.clientHeight, it.scrollWidth - it.clientWidth]);
      expect(over).toEqual([0, 0]);
    }
  });
}

test("what to do before a fix shows is in sight", async ({ page }) => {
  const [first, ...rest] = notebook.notes ?? [];
  if (!first) throw new Error("There are no made-up notes");
  const fixSteps = ["Pull", "Build", "Restart the game"];
  const checked = { ...first, note: { ...first.note, status: "check" as const, fixBranch: "fix/bench", fixSteps } };
  await openPage(page, { ...notebook, notes: [checked, ...rest] });
  await page.getByRole("button", { name: /^Check \d notes/ }).click();
  for (const step of fixSteps) await expect(page.locator(".do-first").getByText(step, { exact: true })).toBeInViewport({ ratio: 1 });
});

test("all new notes are copied at once", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await openPage(page, notebook);
  await goTo(page, "Notes");
  await tab(page, "New").click();
  await page.getByRole("button", { name: /^Copy \d+ new/ }).first().click();
  await expect(page.getByText(/^Copied \d+ note/)).toBeVisible();
});

test("a new version is offered at the top, and why it couldn't be installed is said", async ({ page }) => {
  const update = { ...OVERVIEW.update, stage: "ready" as const, found: "0.2.0" };
  const why = "You're writing a note. Save it or throw it away first.";
  await openPage(page, { ...notebook, overview: { ...OVERVIEW, update }, fails: { restart_to_update: why } });
  await page.getByRole("button", { name: "Restart to update" }).click();
  await expect(page.getByRole("alert")).toHaveText(why);
});

test("an AI is connected with one button, and another one with what's copied", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await openPage(page, { ...notebook, others: { connection: { ...CONNECTION, claude: "off", other: "" } } });
  await page.getByRole("button", { name: "Settings" }).click();
  await page.getByRole("button", { name: /^Your AI/ }).click();
  await page.getByRole("button", { name: "Connect Claude Code" }).click();
  await expect.poll(() => commands(page)).toContain("connect_claude");
  await page.getByRole("button", { name: "Copy the settings" }).click();
  await expect(page.getByRole("button", { name: "Copied" })).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(CONNECTION.settings);
});

for (const [width, height] of [[760, 480], [1100, 740], [1920, 1080]] as const) {
  test(`nothing is cut off at ${width} x ${height}`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    const update = { ...OVERVIEW.update, stage: "ready" as const, found: "0.2.0-beta.13" };
    // The longest words at the top: an app that's opening, and a new version.
    const overview = { ...OVERVIEW, update, recording: null, waitingFor: OVERVIEW.recording };
    await openPage(page, { ...notebook, overview, others: { connection: CONNECTION, cloud_copy: CLOUD } });
    await expect(page.getByRole("status")).toHaveText("Waiting for The Garden of Forgotten Things to open");
    await goTo(page, "Notes");
    for (const name of ["Check this", "With Claude", "New", "Fixed"]) {
      await tab(page, name).click();
      await expect(rows(page).first()).toBeVisible();
      expect(await cutOff(page)).toEqual([]);
      await rows(page).first().click();
      await expect(page.locator(".one-note")).toBeVisible();
      expect(await cutOff(page)).toEqual([]);
      await goBack(page);
    }
    await page.getByRole("button", { name: "Settings" }).click();
    for (const name of ["Apps", "Making a note", "Your AI", "Cloud copy", "Updates"]) {
      await page.getByRole("navigation", { name: "Settings" }).getByRole("button", { name: new RegExp(`^${name}`) }).click();
      await expect(page.getByRole("heading", { level: 1 })).toHaveText(name === "Apps" ? "Apps Dogear may record" : name);
      await expect(page.locator(".settings .cards")).toBeVisible();
      expect(await cutOff(page)).toEqual([]);
    }
  });
}

for (const [width, height] of [[760, 480], [1100, 740], [1920, 1080]] as const) {
  test(`Home and Statistics fit at ${width} x ${height}`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    await openPage(page, { ...notebook, plans: [PLAN], fixed: FIXED });
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("Too dark by the well");
    expect(await cutOff(page)).toEqual([]);
    await goTo(page, "Statistics");
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("Statistics");
    expect(await cutOff(page)).toEqual([]);
    const outside = (it: Element) => it.scrollWidth - it.clientWidth;
    for (const bar of await page.locator(".bars dd[aria-hidden]").all()) expect(await bar.evaluate(outside)).toBe(0);
    // The days fill the panel, up to the right edge, and none of them is over it.
    const today = page.locator(".calendar .today");
    const [day, panel] = [(await today.boundingBox())!, (await page.locator(".calendar").boundingBox())!];
    expect(Math.abs(day.x + day.width - panel.x - panel.width)).toBeLessThan(1);
    expect(Math.abs(day.width - day.height)).toBeLessThan(0.1);
    // Each day's name is beside its row, and the rows are over the line under them.
    const [names, first] = [page.locator(".calendar .weekdays span"), page.locator(".calendar .weeks > div:nth-child(2) u")];
    for (let at = 0; at < 7; at++) {
      const [name, row] = [(await names.nth(at).boundingBox())!, (await first.nth(at).boundingBox())!];
      expect(Math.abs(name.y - row.y)).toBeLessThan(1);
      expect(name.x).toBeLessThan(row.x);
    }
    const [last, line] = [(await first.last().boundingBox())!, (await page.locator(".calendar footer").boundingBox())!];
    expect(last.y + last.height).toBeLessThan(line.y);
    await today.hover();
    await expect(page.locator(".light-card")).toBeInViewport({ ratio: 1 });
    await expect(page.locator(".light-card")).toContainText("2 fixed");
  });
}

test("Home goes to the notes to check, and on with the plan", async ({ page }) => {
  await openPage(page, { ...notebook, plans: [PLAN] });
  await page.getByRole("button", { name: "Check 2 notes" }).click();
  await expect(page.getByText("Added a lamp by the well.")).toBeVisible();
  await goTo(page, "Home");
  await page.getByRole("button", { name: /^Go on with the test plan/ }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Pull and build. If it fails, stop and copy the error");
});

test("the note box saves what you type", async ({ page }) => {
  await page.setViewportSize({ width: 520, height: 520 });
  await openPage(page, { label: "note", noteBox: NOTE_BOX });
  await expect(page.getByRole("textbox")).toBeFocused();
  await page.keyboard.type("The door is stuck");
  expect(await cutOff(page)).toEqual([]);
  await page.keyboard.press("Enter");
  await expect.poll(() => sent(page)).toContainEqual(["save_note", { text: "The door is stuck", marks: [] }]);
});

for (const [size, width, height] of [
  [[1600, 900], 960, 672],
  // As narrow as it gets, beside a tall picture.
  [[500, 1000], 620, 852],
] as const) {
  test(`a circle is saved where it was dragged, on a picture of ${size.join(" x ")}`, async ({ page }) => {
    await page.setViewportSize({ width: 520, height: 520 });
    const picture = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='16' height='9'/>";
    await openPage(page, { label: "note", noteBox: { ...NOTE_BOX, picture, pictureSize: [...size] } });
    await page.getByRole("button", { name: "Draw on the picture" }).click();
    // The app makes the window this large.
    await page.setViewportSize({ width, height });
    const canvas = await page.getByTestId("canvas").boundingBox();
    if (!canvas) throw new Error("There's no picture to draw on");
    expect(canvas.width / canvas.height).toBeCloseTo(size[0] / size[1], 2);
    await page.mouse.move(canvas.x + canvas.width / 4, canvas.y + canvas.height / 4);
    await page.mouse.down();
    await page.mouse.move(canvas.x + canvas.width / 2, canvas.y + canvas.height / 2, { steps: 3 });
    await page.mouse.up();
    // The caret is still in the box.
    await page.keyboard.type("Here");
    expect(await cutOff(page)).toEqual([]);
    await page.keyboard.press("Enter");
    const saved = (await sent(page)).find(([command]) => command === "save_note")?.[1] as { text: string; marks: Mark[] };
    expect([saved.text, saved.marks.length, saved.marks[0]?.shape]).toEqual(["Here", 1, "circle"]);
    [0.25, 0.25].forEach((part, at) => expect(saved.marks[0]?.from[at]).toBeCloseTo(part, 2));
    [0.5, 0.5].forEach((part, at) => expect(saved.marks[0]?.to[at]).toBeCloseTo(part, 2));
  });
}
