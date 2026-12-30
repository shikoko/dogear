import { expect, test } from "@playwright/test";
import { NOTES, NOTE_BOX, OVERVIEW, PLAN, step } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const LONG = "The third lamp stays dark until you stand right under it, and then it's so bright that nothing else can be seen by the well";
const walk = step("Walk to the well");
const made = [LONG, "Two blink", "One hums", "One is red", "One is gone"].map((text, at) => {
  const [first] = NOTES;
  return { ...first!, id: `made-${at}`, note: { ...first!.note, text, status: "new" as const, fix: "", plan: PLAN.name, step: walk.key } };
});
const plan = { ...PLAN, before: {}, sections: [{ name: "", about: "", steps: [walk, step("Walk home")] }], on: walk.key, noted: { [walk.key]: made.map((it) => it.id) } };

test("the small box has the notes you made at the step, and Wrong doesn't ask why", async ({ page }) => {
  await page.setViewportSize({ width: 520, height: 520 });
  await openPage(page, { label: "note", noteBox: { ...NOTE_BOX, plan, made, project: "Lantern" }, plans: [plan], notes: made });
  await expect(page.locator(".noted")).toHaveCount(3);
  await expect(page.getByText("and 2 more notes")).toBeVisible();
  expect(await cutOff(page)).toEqual([]);
  await page.keyboard.press("w");
  await expect(page.locator(".what")).toContainText("Walk home");
  expect((await sent(page)).find(([command]) => command === "wrong_as_noted")?.[1]).toMatchObject({ name: plan.name, key: walk.key });
});

for (const [step, words] of [["Step 9 of 13", "It's about step 9"], ["Step 10 of 13, note 2 of 3", "It's about step 10"]] as const) {
  test(`a note while testing can be about something else than ${step}`, async ({ page }) => {
    await page.setViewportSize({ width: 520, height: 212 });
    const picture = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='16' height='9'/>";
    await openPage(page, { label: "note", noteBox: { ...NOTE_BOX, step, picture, pictureSize: [1600, 900] } });
    const box = page.getByLabel("What's wrong?");
    await box.fill("The cat");
    await expect(page.locator(".about strong")).toHaveText(step);
    await page.getByRole("button", { name: "Not about it" }).click();
    await expect(page.locator(".about strong")).toHaveText("The Garden of Forgotten Things");
    // The words and the caret stay.
    await page.keyboard.type(" walks");
    await expect(box).toHaveValue("The cat walks");
    expect(await cutOff(page)).toEqual([]);
    const [button, fold] = [await page.getByRole("button", { name: words }).boundingBox(), await page.locator(".fold").boundingBox()];
    expect(button!.x + button!.width).toBeLessThanOrEqual(fold!.x);
  });
}

test("in the notebook they say why it's wrong, and then it asks what else is", async ({ page }) => {
  await openPage(page, { label: "notebook", overview: OVERVIEW, notes: made, plans: [plan] });
  await page.getByRole("navigation").getByRole("button", { name: /^Rainy evenings/ }).first().click();
  await expect(page.getByRole("heading", { name: "Notes you made here" })).toBeVisible();
  await page.keyboard.press("w");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Walk home");
  await page.keyboard.press("ArrowLeft");
  await page.getByRole("button", { name: "Wrong", exact: true }).click();
  await expect(page.getByLabel("What else is wrong?")).toHaveValue("");
});
