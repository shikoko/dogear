import { cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { Notebook } from "./Notebook";
import { NotReadyBox } from "./NotReady";
import type { Plan } from "./planApi";
import { plan } from "./testPlan";

const api = vi.hoisted(() => ({ overview: vi.fn(), notes: vi.fn(), fixedNotes: vi.fn(), onChanged: vi.fn() }));
const planApi = vi.hoisted(() => ({ plans: vi.fn(), goToStep: vi.fn(), answerStep: vi.fn(), planResults: vi.fn(), endPlan: vi.fn(), planAfter: vi.fn() }));
vi.mock("./api", () => api);
vi.mock("./planApi", () => planApi);
vi.mock("./filmApi", () => ({ films: async () => [] }));
vi.mock("./wikiApi", () => ({ pages: async () => [] }));
vi.mock("./caseApi", () => ({ cases: async () => [] }));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({ isMaximized: async () => false }) }));
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset:${path}` }));
vi.mock("./usePeople");

const waiting = plan({ name: "sea", title: "The sea at night", notReady: "a fix is being merged", answers: { "Build it": { verdict: "done" } } });
let shown: Plan[];

beforeEach(() => {
  localStorage.clear();
  for (const command of [...Object.values(api), ...Object.values(planApi)]) command.mockReset().mockResolvedValue(undefined);
  const settings = { shortcut: "Alt+Q", seconds: 10, paused: false, apps: [{ exe: "a.exe", project: "Lantern" }], names: {} };
  const problems = { recordingProblem: "", settingsProblem: "", shortcutProblem: "" };
  api.overview.mockResolvedValue({ settings, folder: "", recording: null, waitingFor: null, secondsRange: [3, 30], running: [], update: { stage: "idle" }, ...problems });
  api.notes.mockResolvedValue([]);
  api.fixedNotes.mockResolvedValue([]);
  planApi.plans.mockImplementation(async () => shown);
  Element.prototype.scrollIntoView = vi.fn();
});
afterEach(cleanup);

/** Gives what the app calls when its files change. */
async function open(...plans: Plan[]) {
  shown = plans;
  let changed = () => {};
  api.onChanged.mockImplementation(async (then: () => void) => {
    changed = then;
    return () => {};
  });
  render(<Notebook />);
  await screen.findByRole("navigation");
  return () => changed();
}
const page = () => screen.getByRole("main");
const title = () => page().querySelector("h1")?.textContent;
const list = () => within(screen.getByRole("navigation"));

it("says why instead of the steps, and shows them once it's ready", async () => {
  const user = userEvent.setup();
  const changed = await open(waiting);
  await user.click(await list().findByRole("button", { name: /^The sea at night/ }));
  expect(title()).toBe("This plan isn't ready yet");
  expect(page().textContent).toContain("A fix is being merged");
  expect(page().textContent).not.toContain("Walk in the rain");
  // The keys of a step do nothing meanwhile.
  planApi.goToStep.mockClear();
  await user.keyboard("wsc");
  expect([planApi.answerStep, planApi.goToStep, planApi.planResults].map((it) => it.mock.calls.length)).toEqual([0, 0, 0]);

  shown = [{ ...waiting, notReady: "", on: "Walk in the rain" }];
  changed();
  await waitFor(() => expect(screen.queryByText("This plan isn't ready yet")).toBeNull());
  expect(title()).toBe("Walk in the rain");
});

it("has its sign in the list, and goes on to a plan that's ready", async () => {
  const user = userEvent.setup();
  await open(waiting, plan({ name: "rain", title: "Rain" }));
  const item = await list().findByRole("button", { name: /^The sea at night/ });
  expect(within(item).getByTitle("Not ready yet: a fix is being merged")).toBeTruthy();
  await user.click(item);
  await user.keyboard("{Enter}");
  await waitFor(() => expect(title()).toBe("Build it"));
});

it("is only on Home when there's nothing else to test", async () => {
  const user = userEvent.setup();
  await open(waiting, plan({ name: "rain", title: "Rain" }));
  expect(await within(page()).findByRole("heading", { name: "Rain" })).toBeTruthy();
  cleanup();
  await open(waiting);
  expect((await within(page()).findByText(/^Not ready yet/)).textContent).toBe("Not ready yet: a fix is being merged");
  await user.click(within(page()).getByRole("button", { name: "See it" }));
  expect(title()).toBe("This plan isn't ready yet");
  await user.keyboard("{Enter}");
  await waitFor(() => expect(title()).not.toBe("This plan isn't ready yet"));
});

it("closes the small box", async () => {
  const onClose = vi.fn();
  render(<NotReadyBox plan={waiting} onClose={onClose} />);
  expect(document.body.textContent).toContain("This plan isn't ready yetA fix is being merged");
  await userEvent.click(screen.getByRole("button", { name: /Close/ }));
  expect(onClose).toHaveBeenCalledOnce();
});
