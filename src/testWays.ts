// How the tests go around in the notebook.
import { screen, within } from "@testing-library/react";
import type { UserEvent } from "@testing-library/user-event";

export const menu = () => within(screen.getByRole("navigation", { name: "Notebook" }));
export const inMenu = (name: string | RegExp) => menu().getByRole("button", { name });

/** To a place, once the notebook shows. */
export async function goTo(user: UserEvent, place: string) {
  await screen.findByRole("navigation", { name: "Notebook" });
  await user.click(inMenu(new RegExp(`^${place}`)));
}

/** The button that lists other notes: "New", or "Fixed". */
export const tab = (name: string) => within(screen.getByRole("group", { name: "Which notes" })).getByRole("button", { name: new RegExp(`^${name}`) });

/** What the notes in the list say, from top to bottom. */
export const rows = () => [...document.querySelectorAll(".note-row strong")].map((it) => it.textContent);
export const row = (text: string) => {
  const found = [...document.querySelectorAll<HTMLElement>(".note-row")].find((it) => it.querySelector("strong")?.textContent === text);
  if (!found) throw new Error(`There's no row that says ${text}, only ${rows().join(", ")}`);
  return found;
};

/** What the button back says. Nothing at a place from the menu. */
export const wayBack = () => document.querySelector(".go-back")?.textContent?.trim();
export const goBack = (user: UserEvent) => user.click(document.querySelector(".go-back") as HTMLElement);

/** Something behind the three dots. */
export async function more(user: Pick<UserEvent, "click">, name: string | RegExp) {
  await user.click(screen.getByRole("button", { name: "More" }));
  await user.click(screen.getByRole("button", { name }));
}

/** The page with every step of the plan that's open. */
export const allSteps = (user: Pick<UserEvent, "click">) => user.click(screen.getByRole("button", { name: "All steps" }));
