// How the browser tests go around in the notebook.
import { expect, type Page } from "@playwright/test";

/** The menu on the left. */
export const menu = (page: Page) => page.getByRole("navigation", { name: "Notebook" });
/** A place in it, with or without a number. */
export const inMenu = (page: Page, place: string) => menu(page).getByRole("button", { name: new RegExp(`^${place}( \\d+)?$`) });
export const goTo = (page: Page, place: string) => inMenu(page, place).click();

/** One of the pages of the notes: "New", or "Fixed". */
export const tab = (page: Page, name: string) => page.getByRole("group", { name: "Which notes" }).getByRole("button", { name: new RegExp(`^${name}`) });
/** The notes in the list, or the one that says this. */
export const rows = (page: Page, says?: string | RegExp) => page.locator(".note-row", says ? { hasText: says } : undefined);

/** Opens a note from the page of the notes that it's on. */
export async function openNote(page: Page, on: string, says: string | RegExp) {
  await goTo(page, "Notes");
  await tab(page, on).click();
  await rows(page, says).first().click();
}

/** A plan or a round, on the page with them all. */
export const plan = (page: Page, name: string | RegExp) => page.locator(".plans-page").getByRole("button", { name });

export async function openPlan(page: Page, name: string | RegExp = /^Rainy evenings/) {
  await goTo(page, "Test plans");
  await plan(page, name).first().click();
}

/** A film, on the page with them all. */
export const film = (page: Page, title: string) => page.locator(":is(.page-cards, .in-cards) .card", { hasText: title });

export async function seeFilm(page: Page, title: string) {
  await goTo(page, "Films");
  await film(page, title).click();
}

/** What's open, or the page with every step. */
export const top = (page: Page) => page.locator(".crumb");
export const goBack = (page: Page) => page.locator(".go-back").click();

/** Something behind the button with the three dots. */
export async function more(page: Page, name: string | RegExp) {
  await page.getByRole("button", { name: "More", exact: true }).click();
  await page.locator(".more .menu").getByRole("button", { name }).click();
}

/** The page with every step of the plan that's open. */
export const allSteps = (page: Page) => page.getByRole("button", { name: "All steps" }).click();

export async function openStep(page: Page, name: string | RegExp) {
  await allSteps(page);
  await page.locator(".steps-page .step").and(page.getByRole("button", { name })).first().click();
  await expect(page.locator(".steps-page")).toHaveCount(0);
}
