import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { roundOf } from "./lib/rounds";
import type { Plan } from "./planApi";
import { RoundPage } from "./RoundPage";
import { plan, step } from "./testPlan";

afterEach(cleanup);
const onPlan = vi.fn();
beforeEach(() => onPlan.mockReset());

const steps = [{ name: "", about: "", steps: [step("Look"), step("Listen")] }];
const inRound = (number: number, title: string, rest: Partial<Plan> = {}) =>
  plan({ name: `${number}`, title, round: "The big build", part: { number, of: null }, sections: steps, begun: false, on: "Look", ...rest });
const open = (...plans: Plan[]) => render(<RoundPage round={roundOf(plans[0], plans)!} notes={[]} onPlan={onPlan} />);

const LAMPS = inRound(1, "The lamps come on at dusk", { answers: { Look: { verdict: "done" }, Listen: { verdict: "wrong" } } });
const RAIN = inRound(2, "Walking in the rain", { ended: true });
const SEA = inRound(3, "The sea at night", { answers: { Look: { verdict: "done" } }, begun: true, on: "Listen" });
const BAKER = inRound(4, "The baker's new words");

it("shows every plan in its order, with how far you are in each and in all of them", () => {
  open(LAMPS, RAIN, SEA, BAKER);
  expect(screen.getByRole("heading", { name: "The big build" })).toBeTruthy();
  expect(screen.getByText("2 of 4 plans, 3 of 8 steps")).toBeTruthy();
  const rows = screen.getAllByRole("listitem");
  expect(rows.map((it) => within(it).getAllByRole("button")[0].textContent)).toEqual([
    "1The lamps come on at dusk",
    "2Walking in the rain",
    "3The sea at night",
    "4The baker's new words",
  ]);
  expect(rows.map((it) => it.className)).toEqual(["over", "over", "next", ""]);
  expect(within(rows[0]).getByTitle("Finished")).toBeTruthy();
  expect(within(rows[1]).getByTitle("You ended it")).toBeTruthy();
});

it("goes on where you are with Enter, and opens the plan you press", async () => {
  open(LAMPS, RAIN, SEA, BAKER);
  await userEvent.keyboard("{Enter}");
  expect(onPlan).toHaveBeenLastCalledWith(SEA);
  await userEvent.click(screen.getByRole("button", { name: "Go on" }));
  expect(onPlan).toHaveBeenLastCalledWith(SEA);
  await userEvent.click(screen.getByRole("button", { name: /The baker's new words/ }));
  expect(onPlan).toHaveBeenLastCalledWith(BAKER);
});

it("says which plans aren't ready, and goes past them", async () => {
  const why = "a fix is being merged";
  open(LAMPS, { ...SEA, notReady: why }, BAKER);
  const row = screen.getAllByRole("listitem")[1]!;
  expect(within(row).getByTitle(`Not ready yet: ${why}`)).toBeTruthy();
  expect(row.querySelector(".lights")).toBeNull();
  await userEvent.keyboard("{Enter}");
  expect(onPlan).toHaveBeenLastCalledWith(BAKER);
  cleanup();
  open(LAMPS, { ...SEA, notReady: why });
  expect(screen.getByRole("button", { name: "Go on" }).title).toBe(LAMPS.title);
});

it("has nothing to go on with once Claude has all the results", async () => {
  open({ ...LAMPS, answers: { Look: { verdict: "done", told: true }, Listen: { verdict: "wrong", told: true } } });
  expect(screen.queryByRole("button", { name: "Go on" })).toBeNull();
  await userEvent.keyboard("{Enter}");
  expect(onPlan).not.toHaveBeenCalled();
});
