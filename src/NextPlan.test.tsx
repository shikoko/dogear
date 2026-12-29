import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { NoteView } from "./api";
import { stepsOf } from "./lib/plans";
import { NoteBox } from "./NoteBox";
import type { Answer, Plan } from "./planApi";
import { plan } from "./testPlan";

const notes = vi.hoisted(() => ({ noteBox: vi.fn(), discardNote: vi.fn(), fitNote: vi.fn(), onNoteBox: vi.fn() }));
vi.mock("./api", () => notes);
const api = vi.hoisted(() => ({ goOnInBox: vi.fn(), planAfter: vi.fn(), planResults: vi.fn(), toldResults: vi.fn(), goToStep: vi.fn() }));
vi.mock("./planApi", () => api);
vi.mock("./runApi", () => ({ runs: () => new Promise(() => {}), onRun: async () => () => {} }));
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset:${path}` }));

const writeText = vi.fn<(text: string) => Promise<void>>();
const next = plan({ name: "baker", title: "The baker's new words", round: "The big build", part: { number: 4, of: null } });
const over = (told: boolean, rest: Partial<Plan> = {}) => {
  const answers = Object.fromEntries(stepsOf(plan()).map(({ key }) => [key, { verdict: "done", told } satisfies Answer]));
  return plan({ on: "", answers, ...rest });
};
let shown: Plan;

beforeEach(() => {
  for (const command of [...Object.values(notes), ...Object.values(api)]) command.mockReset().mockResolvedValue(undefined);
  const rest = { number: 1, project: "Lantern", projects: [], checks: null, notes: [], running: [], version: "", planShortcut: "Alt+A", offline: false, free: false };
  notes.noteBox.mockImplementation(async () => ({ ...rest, plan: shown }) as unknown as NoteView);
  notes.onNoteBox.mockResolvedValue(() => {});
  api.planAfter.mockResolvedValue(next);
  api.planResults.mockResolvedValue({ text: "How it went", notes: [] });
  api.toldResults.mockImplementation(async () => void (shown = over(true)));
  writeText.mockReset().mockResolvedValue(undefined);
});
afterEach(cleanup);

async function open(plan: Plan) {
  shown = plan;
  const user = userEvent.setup();
  Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
  render(<NoteBox />);
  await screen.findByRole("main");
  return user;
}
const keys = () => [...document.querySelectorAll("footer > .switch")].map((it) => it.textContent);

it("names the next plan at the end, and Enter goes on with it once the results are copied", async () => {
  const user = await open(over(false));
  expect(await screen.findByText("Next: 4. The baker's new words")).toBeTruthy();
  expect(keys()).toEqual(["Enter Copy results", "N Next plan", "Esc Close"]);
  await user.keyboard("{Enter}");
  expect(await screen.findByText("Copied. Paste it to Claude.")).toBeTruthy();
  await waitFor(() => expect(keys()).toEqual(["Enter Next plan", "C Copy again", "Esc Close"]));
  expect(api.goOnInBox).not.toHaveBeenCalled();
  await user.keyboard("c");
  await waitFor(() => expect(writeText).toHaveBeenCalledTimes(2));
  await user.keyboard("{Enter}");
  expect(api.goOnInBox).toHaveBeenCalledWith(next);
});

it("goes on with N, also before the results are copied", async () => {
  const user = await open(over(false));
  await user.click(await screen.findByRole("button", { name: "N Next plan" }));
  await user.keyboard("n");
  expect(api.goOnInBox).toHaveBeenCalledTimes(2);
  expect(writeText).not.toHaveBeenCalled();
});

it("says why, if the next plan is gone", async () => {
  api.goOnInBox.mockRejectedValue("That plan isn't there any more.");
  const user = await open(over(true));
  await screen.findByRole("button", { name: "Enter Next plan" });
  await user.keyboard("{Enter}");
  expect((await screen.findByRole("alert")).textContent).toBe("That plan isn't there any more.");
});

it("says so if there's nothing else to test, and Enter copies the results as ever", async () => {
  api.planAfter.mockResolvedValue(null);
  const user = await open(over(true));
  expect(await screen.findByText("There's nothing else to test now.")).toBeTruthy();
  expect(keys()).toEqual(["Enter Copy results", "Esc Close"]);
  await user.keyboard("n{Enter}");
  await waitFor(() => expect(writeText).toHaveBeenCalledWith("How it went"));
  expect(api.goOnInBox).not.toHaveBeenCalled();
});

it("doesn't look for another plan while there are steps left", async () => {
  await open(plan());
  expect(screen.getByText("Step 1 of 5")).toBeTruthy();
  expect(api.planAfter).not.toHaveBeenCalled();
});

it("goes on from a plan that isn't ready", async () => {
  const user = await open(plan({ notReady: "a fix is being merged" }));
  expect(await screen.findByText("Next: 4. The baker's new words")).toBeTruthy();
  await user.keyboard("{Enter}");
  expect(api.goOnInBox).toHaveBeenCalledWith(next);
});
