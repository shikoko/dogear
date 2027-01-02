import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";
import { RunOver } from "./RunOver";
import { plan } from "./testPlan";
import { testRun } from "./testRuns";
import type { TestRun } from "./testRunApi";
import type { Spot } from "./usePlaces";

const onShow = vi.fn();
const its = (run?: Partial<TestRun>) => plan({ title: "Rainy evenings", ...(run && { run: testRun([], run) }) });
const page = (run?: Partial<TestRun>, at: Spot = { is: "notes" }) => <RunOver plans={[its(run)]} at={at} onShow={onShow} />;
const key = `${its().project}/${its().name}`;

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

it("says that a run is over that was going on, and shows how it went", async () => {
  const { rerender } = render(page({}));
  // That one was over before you opened the notebook.
  expect(screen.queryByRole("status")).toBeNull();
  rerender(page({ ended: "" }));
  expect(screen.queryByRole("status")).toBeNull();
  rerender(page({}));
  expect(screen.getByRole("status").textContent).toContain('The run of "Rainy evenings" is over.');
  await userEvent.click(screen.getByRole("button", { name: "See how it went" }));
  expect(onShow).toHaveBeenCalledOnce();
  rerender(page({}, { is: "run", key }));
  rerender(page({}));
  expect(screen.queryByRole("status")).toBeNull();
});

it("isn't there if you're looking at the run, and goes away with Not now", async () => {
  const { rerender } = render(page({ ended: "" }, { is: "plan", key }));
  rerender(page({}, { is: "plan", key }));
  expect(screen.queryByRole("status")).toBeNull();
  rerender(page({ ended: "" }));
  rerender(page({ cut: "closed" }));
  expect(screen.getByRole("status").textContent).toContain("stopped early");
  await userEvent.click(screen.getByRole("button", { name: "Not now" }));
  expect(screen.queryByRole("status")).toBeNull();
});
