import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { NoteView } from "./api";
import { NoteBox } from "./NoteBox";
import { Notebook } from "./Notebook";
import type { Plan } from "./planApi";
import { plan } from "./testPlan";
import { goBack, goTo, inMenu, wayBack } from "./testWays";

const api = vi.hoisted(() => ({ overview: vi.fn(), notes: vi.fn(), fixedNotes: vi.fn(), noteBox: vi.fn(), fitNote: vi.fn(), onChanged: vi.fn(), onNoteBox: vi.fn() }));
const planApi = vi.hoisted(() => ({ plans: vi.fn(), goToStep: vi.fn() }));
vi.mock("./api", () => api);
vi.mock("./planApi", () => planApi);
vi.mock("./filmApi", () => ({ films: async () => [] }));
vi.mock("./wikiApi", () => ({ pages: async () => [] }));
vi.mock("./caseApi", () => ({ cases: async () => [] }));
vi.mock("./runApi", () => ({ runs: () => new Promise(() => {}), onRun: async () => () => {} }));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({ isMaximized: async () => false }) }));
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset:${path}` }));
vi.mock("./usePeople");

const sea = plan({ name: "sea", title: "The sea at night", begun: true, on: "Build it" });
const rain = plan({ name: "rain", title: "Rain", begun: true, on: "Walk in the rain" });
const nowhere = { project: "", plan: "", times: 0 };

let inBox: typeof nowhere;
/** The app says that something changed. */
let changed: () => void;
/** The app says that the small box shows something else. */
let opened: () => void;

beforeEach(() => {
  localStorage.clear();
  inBox = nowhere;
  for (const command of [...Object.values(api), ...Object.values(planApi)]) command.mockReset().mockResolvedValue(undefined);
  const settings = { shortcut: "Alt+Q", seconds: 10, paused: false, apps: [{ exe: "a.exe", project: "Lantern" }], names: {} };
  const rest = { settings, folder: "", recording: null, waitingFor: null, secondsRange: [3, 30], running: [], update: { stage: "idle" } };
  api.overview.mockImplementation(async () => ({ ...rest, recordingProblem: "", settingsProblem: "", shortcutProblem: "", inBox }));
  api.notes.mockResolvedValue([]);
  api.fixedNotes.mockResolvedValue([]);
  api.onChanged.mockImplementation(async (then: () => void) => {
    changed = then;
    return () => {};
  });
  api.onNoteBox.mockImplementation(async (then: () => void) => {
    opened = then;
    return () => {};
  });
  planApi.plans.mockResolvedValue([sea, rain]);
  Element.prototype.scrollIntoView = vi.fn();
});
afterEach(cleanup);

/** You go on to this plan in the small box. */
const inBoxTo = (name: string, project = "Lantern") => {
  inBox = { project, plan: name, times: inBox.times + 1 };
  act(() => changed());
};
const title = () => screen.getByRole("main").querySelector("h1")?.textContent;

it("goes along in the notebook when the small box goes on to another plan", async () => {
  const user = userEvent.setup();
  render(<Notebook />);
  await goTo(user, "Test plans");
  await user.click(screen.getByRole("button", { name: /^The sea at night/ }));
  await waitFor(() => expect(title()).toBe("Build it"));
  planApi.goToStep.mockClear();
  inBoxTo("rain");
  await waitFor(() => expect(title()).toBe("Walk in the rain"));
  expect([wayBack(), planApi.goToStep.mock.calls]).toEqual(["Test plans", []]);
  // You go back to the first one, and it stays there until the small box goes on again.
  await goBack(user);
  await user.click(screen.getByRole("button", { name: /^The sea at night/ }));
  act(() => changed());
  await waitFor(() => expect(title()).toBe("Build it"));
  inBoxTo("rain");
  await waitFor(() => expect(title()).toBe("Walk in the rain"));
});

it("goes along to another project too, and shows that one's pages from then on", async () => {
  localStorage.setItem("project", "Lantern");
  planApi.plans.mockResolvedValue([sea, { ...rain, project: "Garden" }]);
  const user = userEvent.setup();
  render(<Notebook />);
  await goTo(user, "Test plans");
  await user.click(screen.getByRole("button", { name: /^The sea at night/ }));
  inBoxTo("rain", "Garden");
  await waitFor(() => expect(title()).toBe("Walk in the rain"));
  expect(localStorage.getItem("project")).toBe("Garden");
});

it("stays where it is in the notebook if that's no plan", async () => {
  inBox = { ...nowhere, plan: "sea", times: 3 };
  render(<Notebook />);
  await screen.findByRole("navigation", { name: "Notebook" });
  inBoxTo("rain");
  await waitFor(() => expect(api.overview).toHaveBeenCalledTimes(2));
  expect(inMenu(/^Home/).getAttribute("aria-pressed")).toBe("true");
});

it("shows the step you went to last in the small box, also if the one before it is read later", async () => {
  const view = (plan: Plan) => ({ number: 1, project: "Lantern", projects: [], checks: null, notes: [], running: [], version: "", planShortcut: "Alt+A", plan }) as unknown as NoteView;
  api.noteBox.mockResolvedValue(view(sea));
  render(<NoteBox />);
  await screen.findByText("Build it");
  let late: (view: NoteView) => void = () => {};
  api.noteBox.mockReturnValueOnce(new Promise((resolve) => void (late = resolve)));
  act(() => opened());
  api.noteBox.mockResolvedValue(view(rain));
  act(() => opened());
  await screen.findByText("Walk in the rain");
  await act(async () => late(view(sea)));
  expect(screen.queryByText("Build it")).toBeNull();
});
