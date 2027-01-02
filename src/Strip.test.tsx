import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import type { Told } from "./runApi";
import { Strip } from "./Strip";

let now: Told;
let tell: () => void = () => {};
vi.mock("./runApi", () => ({
  toldRun: () => Promise.resolve(now),
  onTold: (handler: () => void) => {
    tell = handler;
    return Promise.resolve(() => {});
  },
}));
afterEach(cleanup);

it("says which step a test run is at, and when it's over", async () => {
  const run = { command: "", state: "running", seconds: 0, shortcut: "Alt+A" } as const;
  now = { ...run, step: { at: 4, of: 7, title: "The lamps come on" } };
  render(<Strip />);
  expect((await screen.findByRole("status")).textContent).toBe("Step 4 of 7The lamps come onAlt+Astops it");
  now = { ...run, step: { at: 0, of: 0, title: "", back: true } };
  await act(async () => tell());
  expect(screen.getByRole("status").textContent).toBe("Your story is coming backLeave the app open");
  now = { ...run, shortcut: "", step: { at: 0, of: 7, title: "" } };
  await act(async () => tell());
  expect(screen.getByRole("status").textContent).toBe("The test run is overDogear has the films");
});
