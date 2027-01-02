import { expect, type Page, test } from "@playwright/test";
import type { PhoneIn, ToScan } from "../src/phonesApi";
import { CLOUD, CONNECTION, minutesAgo, OVERVIEW, TOGETHER } from "./made-up";
import { cutOff, openPage } from "./stand-in";

/** As big as a real one, with a pattern instead of a link. */
const ROWS = Array.from({ length: 37 }, (_, y) => Array.from({ length: 37 }, (_, x) => ((x * y + x + 3 * y) % 5 < 2 ? "#" : ".")).join(""));
const CODE: ToScan = { rows: ROWS, letters: "K7QF-2MXD", until: minutesAgo(-5) };
const PHONES: PhoneIn[] = [
  { number: 1, person: { number: 1, name: "Bogdan" }, made: minutesAgo(9000), last: minutesAgo(5), locks: true, sees: null },
  { number: 2, person: { number: 2, name: "Maximiliana-Alexandra" }, made: minutesAgo(3000), last: minutesAgo(1500), locks: false, sees: ["The Garden of Forgotten Things", "Lantern", "Diary"] },
  { number: 3, person: { number: 1, name: "Bogdan" }, made: minutesAgo(500), last: minutesAgo(0), locks: true, sees: null },
];

async function open(page: Page, others: Record<string, unknown>) {
  await openPage(page, { label: "notebook", overview: OVERVIEW, others: { connection: CONNECTION, cloud_copy: { ...CLOUD, stage: "on" }, people: TOGETHER, phone_code: CODE, ...others } });
  await page.getByRole("button", { name: "Settings" }).click();
  await page.getByRole("button", { name: /^Your iPhone/ }).click();
}

for (const width of [760, 900, 1280]) {
  test(`letting an iPhone in fits, at ${width}`, async ({ page }) => {
    await page.setViewportSize({ width, height: 760 });
    await open(page, { phones: { phones: PHONES, waits: { until: CODE.until, scanned: false } } });
    await expect(page.getByText("3 iPhones are in")).toBeVisible();
    expect(await cutOff(page)).toEqual([]);
    await page.getByRole("button", { name: "Show the code" }).click();
    const code = page.getByRole("img", { name: "The code to scan" });
    await expect(code).toBeVisible();
    // A camera across the desk has to read it, so its squares are never smaller.
    expect((await code.boundingBox())!.width / (ROWS.length + 8)).toBeGreaterThan(5);
    await page.getByRole("button", { name: "Remove" }).nth(1).click();
    expect(await cutOff(page)).toEqual([]);
  });
}

test("without a cloud copy it leads to where you set one up", async ({ page }) => {
  await open(page, { people: { called: "", canShare: false, projects: [], out: [] }, cloud_copy: { ...CLOUD, stage: "off" } });
  await page.getByRole("button", { name: "Set up the cloud copy" }).click();
  await expect(page.getByRole("heading", { name: "Cloud copy", level: 1 })).toBeVisible();
});
