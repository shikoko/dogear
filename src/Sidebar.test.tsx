import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";
import type { Film, FilmVersion } from "./filmApi";
import type { Plan } from "./planApi";
import { Sidebar } from "./Sidebar";
import { plan, step } from "./testPlan";

afterEach(cleanup);

const onPlan = vi.fn();
const onRound = vi.fn();
const onFilm = vi.fn();
const sidebar = (plans: Plan[], planOn: string | null = null, films: Film[] = []) => (
  <Sidebar overall="home" people={null} onOverall={vi.fn()} wiki={null} wikiOn={false} onWiki={vi.fn()}
      cases={[]}
      casesOn={false}
      onCases={vi.fn()} notes={[]} status={undefined} onStatus={vi.fn()} plans={plans} planOn={planOn} onPlan={onPlan} onRound={onRound} onAddPlan={vi.fn()} films={films} filmOn={null} onFilm={onFilm}>
    {null}
  </Sidebar>
);
/** What's between the heading and Add a plan. */
function listed() {
  const all = screen.getAllByRole("button").map((it) => it.textContent.trim());
  return all.slice(all.indexOf("Statistics") + 1, all.indexOf("Add a plan"));
}

const part = (number: number, rest: Partial<Plan> = {}) => plan({ name: `part-${number}`, title: `Rain, part ${number} of 5`, ...rest });
const answered = (told: boolean): Partial<Plan> => ({
  sections: [{ name: "", about: "", steps: [step("Look")] }],
  answers: { Look: { verdict: "done", told } },
});

it("lists every plan with something left, in the order the app gives them", async () => {
  render(sidebar([1, 2, 3, 4, 5].map((number) => part(number))));
  expect(listed()).toEqual([1, 2, 3, 4, 5].map((number) => `Rain, part ${number} of 5 5`));
  await userEvent.click(screen.getByRole("button", { name: /part 1 of 5/ }));
  expect(onPlan).toHaveBeenCalledWith(expect.objectContaining({ name: "part-1" }));
});

it("starts a part with its number if its title doesn't", () => {
  const well = { part: { number: 2, of: null } };
  const titles = ["Rain, part 2: the well", "Part 2: The well", "2. The well", "2/5 The well", "The well"];
  render(sidebar(titles.map((title, at) => plan({ name: `${at}`, title, ...well }))));
  expect(listed()).toEqual(["2. Rain, part 2: the well 5", "Part 2: The well 5", "2. The well 5", "2/5 The well 5", "2. The well 5"]);
});

it("puts a plan under Finished once Claude has its results", async () => {
  const unread = plan({ name: "broken", title: "", branch: "", sections: [], unreadable: "There are no steps in this plan." });
  render(sidebar([part(1, answered(true)), part(2, answered(false)), part(3), unread]));
  expect(listed()).toEqual(["Rain, part 2 of 5 0", "Rain, part 3 of 5 5", "broken 0", "Finished 1"]);
  await userEvent.click(screen.getByRole("button", { name: /^Finished/ }));
  expect(listed().slice(-2)).toEqual(["Finished 1", "Rain, part 1 of 5"]);
  expect(screen.getByTitle("Finished")).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: /^Finished/ }));
  expect(listed().at(-1)).toBe("Finished 1");
});

it("keeps the plan that's open where it is", () => {
  const plans = [part(1, answered(true)), part(2)];
  const { rerender } = render(sidebar(plans, "Lantern/part-1"));
  expect(listed()).toEqual(["Rain, part 1 of 5", "Rain, part 2 of 5 5"]);
  rerender(sidebar(plans));
  expect(listed()).toEqual(["Rain, part 2 of 5 5", "Finished 1"]);
});

it("puts a plan that you ended under Finished, with steps left", async () => {
  render(sidebar([part(1, { ended: true }), part(2)]));
  expect(listed()).toEqual(["Rain, part 2 of 5 5", "Finished 1"]);
  await userEvent.click(screen.getByRole("button", { name: /^Finished/ }));
  expect(screen.getByTitle("You ended it")).toBeTruthy();
});

it("has one row for a round, with how many of its plans you're done with", async () => {
  const inRound = (number: number, rest: Partial<Plan> = {}) =>
    plan({ name: `night-${number}`, title: `Night ${number}`, round: "The big build", part: { number, of: null }, ...rest });
  const plans = [inRound(1, answered(false)), inRound(2), inRound(3), plan({ title: "The well" })];
  const { rerender } = render(sidebar(plans, "Lantern/night-2"));
  expect(listed()).toEqual(["The big build 1/3", "The well 5"]);
  const row = screen.getByRole("button", { name: /^The big build/ });
  expect(row.getAttribute("aria-pressed")).toBe("true");
  await userEvent.click(row);
  expect(onRound).toHaveBeenCalledWith(expect.objectContaining({ name: "The big build", plans: plans.slice(0, 3) }));
  // It's finished once Claude has the results of them all.
  rerender(sidebar([1, 2, 3].map((number) => inRound(number, answered(true)))));
  expect(listed()).toEqual(["Finished 1"]);
});

it("has the plans that newer ones replace in the archive, also while you look at one", async () => {
  const old = (number: number) => part(number, { archived: true, newer: ["part-3"] });
  const { rerender } = render(sidebar([old(1), part(3), old(2)]));
  expect(listed()).toEqual(["Rain, part 3 of 5 5", "Archive 2"]);
  await userEvent.click(screen.getByRole("button", { name: /^Archive/ }));
  rerender(sidebar([old(1), part(3), old(2)], "Lantern/part-1"));
  expect(listed()).toEqual(["Rain, part 3 of 5 5", "Archive 2", "Rain, part 1 of 5", "Rain, part 2 of 5"]);
});

it("lists the films, and folds the ones you're through with", async () => {
  const film = (title: string, said: Partial<FilmVersion> = {}): Film => {
    const version = { file: "1.mp4", at: "2026-12-28T20:00:00+00:00", look: "Does it slide?", frame: 0, ...said };
    return { project: "Lantern", name: title, folder: "", title, versions: [version], unreadable: "" };
  };
  render(sidebar([], null, [film("The dog jumps"), film("Rain", { rightAt: "2026" }), film("Snow", { wrongAt: "2026" })]));
  const all = () => screen.getAllByRole("button").map((it) => it.textContent.trim());
  expect(all()).toEqual(expect.arrayContaining(["The dog jumps New", "Finished 2"]));
  await userEvent.click(screen.getByRole("button", { name: /^Finished/ }));
  await userEvent.click(screen.getByRole("button", { name: /^Rain/ }));
  expect(onFilm).toHaveBeenCalledWith(expect.objectContaining({ name: "Rain" }));
});
