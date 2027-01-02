import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import type { Told } from "./runApi";
import { Strip } from "./Strip";
import type { Live } from "./testRunApi";

let now: Told;
let tell: () => void = () => {};
vi.mock("./runApi", () => ({
  toldRun: () => Promise.resolve(now),
  onTold: (handler: () => void) => {
    tell = handler;
    return Promise.resolve(() => {});
  },
}));
const live: Live = { project: "Lantern", name: "rain", step: "lamps", commands: [], at: 2, of: 3, waited: 0, now: { command: "lamps on", place: false, until: null } };
vi.mock("./testRunApi", () => ({ runLive: () => Promise.resolve(live), onRunLive: () => Promise.resolve(() => {}) }));
afterEach(cleanup);

it("says which step a test run is at, and when it's over", async () => {
  const run = { command: "", state: "running", seconds: 0, shortcut: "Alt+A" } as const;
  now = { ...run, step: { at: 4, of: 7, title: "The lamps come on" } };
  render(<Strip />);
  await screen.findByText("lamps on");
  expect(screen.getByRole("status").textContent).toBe("Step 4 of 7The lamps come on2 of 3 lamps onAlt+Astops it");
  now = { ...run, step: { at: 0, of: 0, title: "", back: true } };
  await act(async () => tell());
  expect(screen.getByRole("status").textContent).toBe("Your story is coming backLeave the app open");
  now = { ...run, shortcut: "", step: { at: 0, of: 7, title: "" } };
  await act(async () => tell());
  expect(screen.getByRole("status").textContent).toBe("The run is overNow say how each step went");
  now = { ...run, shortcut: "", step: { at: 0, of: 1, title: "" } };
  await act(async () => tell());
  expect(screen.getByRole("status").textContent).toBe("The run is overNow say how the step went");
  now = { ...run, shortcut: "", step: { at: 0, of: 7, title: "", cut: true } };
  await act(async () => tell());
  expect(screen.getByRole("status").textContent).toBe("The run stopped earlyDogear shows how far it got");
});
