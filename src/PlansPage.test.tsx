import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";
import type { Film, FilmVersion } from "./filmApi";
import { FilmsPage } from "./FilmsPage";
import type { Plan } from "./planApi";
import { PlansPage } from "./PlansPage";
import { plan, step } from "./testPlan";

vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => path }));
afterEach(cleanup);

const onPlan = vi.fn();
const onRound = vi.fn();
const show = (...plans: Plan[]) => render(<PlansPage plans={plans} mixed={false} onPlan={onPlan} onRound={onRound} onAdd={vi.fn()} />);
/** What every row says, and what's folded under them. */
const listed = () => [...document.querySelectorAll("li > button, .archive > button")].map((it) => it.textContent?.trim());
const part = (number: number, rest: Partial<Plan> = {}) => plan({ name: `part-${number}`, title: `Rain, part ${number} of 5`, ...rest });
const answered = (told: boolean): Partial<Plan> => ({
  sections: [{ name: "", about: "", steps: [step("Look")] }],
  answers: { Look: { verdict: "done", told } },
});

it("lists every plan with something left, in the order the app gives them", async () => {
  show(...[1, 2, 3, 4, 5].map((number) => part(number)));
  expect(listed()).toEqual([1, 2, 3, 4, 5].map((number) => `Rain, part ${number} of 5`));
  expect(document.querySelector(".far")?.textContent).toBe("0 of 5");
  await userEvent.click(screen.getByRole("button", { name: /part 1 of 5/ }));
  expect(onPlan).toHaveBeenCalledWith(expect.objectContaining({ name: "part-1" }));
});

it("opens a plan at the step whose light you click", async () => {
  show(part(1));
  await userEvent.click(document.querySelectorAll(".lights u")[1] as Element);
  expect(onPlan).toHaveBeenLastCalledWith(expect.objectContaining({ name: "part-1" }), part(1).sections.flatMap((it) => it.steps)[1]?.key);
});

it("starts a part with its number if its title doesn't", () => {
  const well = { part: { number: 2, of: null } };
  const titles = ["Rain, part 2: the well", "Part 2: The well", "2. The well", "2/5 The well", "The well"];
  show(...titles.map((title, at) => plan({ name: `${at}`, title, ...well })));
  expect(listed()).toEqual(["2. Rain, part 2: the well", "Part 2: The well", "2. The well", "2/5 The well", "2. The well"]);
});

it("puts a plan under Finished once Claude has its results, or you end it", async () => {
  const unread = plan({ name: "broken", title: "", branch: "", sections: [], unreadable: "There are no steps in this plan." });
  show(part(1, answered(true)), part(2, answered(false)), part(3), unread, part(4, { ended: true }));
  expect(listed()).toEqual(["Rain, part 2 of 5", "Rain, part 3 of 5", "broken", "Finished 2"]);
  await userEvent.click(screen.getByRole("button", { name: /^Finished/ }));
  expect(listed().slice(-3)).toEqual(["Finished 2", "Rain, part 1 of 5", "Rain, part 4 of 5"]);
  expect([screen.getByTitle("Finished"), screen.getByTitle("You ended it")].every(Boolean)).toBe(true);
  await userEvent.click(screen.getByRole("button", { name: /^Finished/ }));
  expect(listed().at(-1)).toBe("Finished 2");
});

it("has one row for a round, with how many of its plans you're done with", async () => {
  const inRound = (number: number, rest: Partial<Plan> = {}) =>
    plan({ name: `night-${number}`, title: `Night ${number}`, round: "The big build", part: { number, of: null }, ...rest });
  const plans = [inRound(1, answered(false)), inRound(2), inRound(3), plan({ title: "The well" })];
  show(...plans);
  expect(listed()).toEqual(["The big build1 of 3 plans", "The well"]);
  await userEvent.click(screen.getByRole("button", { name: /^The big build/ }));
  expect(onRound).toHaveBeenCalledWith(expect.objectContaining({ name: "The big build", plans: plans.slice(0, 3) }));
  cleanup();
  // It's finished once Claude has the results of them all.
  show(...[1, 2, 3].map((number) => inRound(number, answered(true))));
  expect(listed()).toEqual(["Finished 1"]);
  expect(screen.getByText(/^There's nothing to test now/)).toBeTruthy();
});

it("has the plans that newer ones replace in the archive", async () => {
  const old = (number: number) => part(number, { archived: true, newer: ["part-3"] });
  show(old(1), part(3), old(2));
  expect(listed()).toEqual(["Rain, part 3 of 5", "Archive 2"]);
  await userEvent.click(screen.getByRole("button", { name: /^Archive/ }));
  expect(listed()).toEqual(["Rain, part 3 of 5", "Archive 2", "Rain, part 1 of 5", "Rain, part 2 of 5"]);
});

it("shows the films, and folds the ones you're through with", async () => {
  const film = (title: string, said: Partial<FilmVersion> = {}): Film => {
    const version = { file: "1.mp4", at: "2026-12-28T20:00:00+00:00", look: "Does it slide?", frame: 0, ...said };
    return { project: "Lantern", name: title, folder: "", title, versions: [version], unreadable: "" };
  };
  const onFilm = vi.fn();
  render(<FilmsPage films={[film("The dog jumps"), film("Rain", { rightAt: "2026" }), film("Snow", { wrongAt: "2026" })]} notes={[]} mixed={false} onFilm={onFilm} />);
  const all = () => screen.getAllByRole("button").map((it) => it.textContent?.trim());
  expect(all()).toEqual(["NewVersion 1The dog jumps", "Finished 2"]);
  await userEvent.click(screen.getByRole("button", { name: /^Finished/ }));
  expect(all().slice(2)).toEqual(["Looks rightVersion 1Rain", "Needs changesVersion 1Snow"]);
  await userEvent.click(screen.getByRole("button", { name: /Rain$/ }));
  expect(onFilm).toHaveBeenCalledWith(expect.objectContaining({ name: "Rain" }));
});
