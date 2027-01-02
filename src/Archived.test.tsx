import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Round } from "./lib/rounds";
import type { Plan } from "./planApi";
import { PlanPage } from "./PlanPage";
import { plan } from "./testPlan";
import { allSteps } from "./testWays";

const api = vi.hoisted(() => ({ putPlanBack: vi.fn(), goToStep: vi.fn() }));
vi.mock("./planApi", () => api);
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => path }));

const [onPlan, onRound] = [vi.fn(), vi.fn()];
beforeEach(() => {
  for (const it of [api.putPlanBack, api.goToStep, onPlan, onRound]) it.mockReset().mockResolvedValue(undefined);
  Element.prototype.scrollIntoView = vi.fn(async () => {});
});
afterEach(cleanup);

const OLD = plan({ title: "The harbour", archived: true, newer: ["sea", "well"], answers: { "Walk in the rain": { verdict: "wrong" } } });
const WELL = plan({ name: "well", title: "The well" });
const ROUND: Round = { key: "big", name: "The big build", plans: [plan({ name: "sea", round: "The big build" })] };
const open = (newer: (Plan | Round)[], old = OLD) => {
  const page = { others: [], notes: [], running: [], onNext: vi.fn(), onPlan, onRound, onNote: vi.fn() };
  render(<PlanPage plan={old} newer={newer} change={async (asked) => (await asked, true)} {...page} />);
};
const title = () => screen.getByRole("heading", { level: 1 }).textContent;

it("says what replaces a plan in the archive, and goes there", async () => {
  open([ROUND, WELL]);
  expect(title()).toBe("This plan is in the archive");
  expect(screen.queryByRole("button", { name: "End plan" })).toBeNull();
  await userEvent.keyboard("{Enter}");
  expect(onRound).toHaveBeenCalledWith(ROUND);
  await userEvent.click(screen.getByRole("button", { name: "The well" }));
  expect(onPlan).toHaveBeenCalledWith(WELL);
});

it("still has every step and answer, and can be put back", async () => {
  open([WELL]);
  await userEvent.click(document.querySelectorAll(".lights u")[2]);
  expect(title()).toBe("Walk in the rain");
  expect(screen.getByRole("button", { name: "Undo" })).toBeTruthy();
  await allSteps(userEvent);
  await userEvent.click(screen.getByRole("button", { name: /Is it too dark/ }));
  await userEvent.click(screen.getByRole("button", { name: "Next step" }));
  expect(title()).toBe("This plan is in the archive");
  await userEvent.click(screen.getByRole("button", { name: "Put it back" }));
  expect(api.putPlanBack).toHaveBeenCalledWith(OLD);
});

it("says so if the plans that replaced it are gone", () => {
  open([]);
  expect(screen.getByText("Those plans aren't here any more.")).toBeTruthy();
  expect(screen.queryByRole("button", { name: /^Go to/ })).toBeNull();
});

it("doesn't say that it isn't ready, once newer ones replace it", () => {
  open([WELL], { ...OLD, notReady: "a fix is being merged" });
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("This plan is in the archive");
  expect(screen.queryByText(/a fix is being merged/)).toBeNull();
});

it("has nothing to put back once all its steps have moved", () => {
  open([WELL], { ...OLD, sections: [] });
  expect(screen.getByText("Newer plans replace it, and all its steps went there with your answers.")).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Put it back" })).toBeNull();
});
