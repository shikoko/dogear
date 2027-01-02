import { act, cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Listed } from "./api";
import { Notebook } from "./Notebook";
import type { Held, Plan } from "./planApi";
import { plan } from "./testPlan";
import { goTo, more, row } from "./testWays";

const api = vi.hoisted(() => ({ overview: vi.fn(), notes: vi.fn(), fixedNotes: vi.fn(), closeNote: vi.fn(), onChanged: vi.fn() }));
const planApi = vi.hoisted(() => ({ plans: vi.fn(), goToStep: vi.fn(), startPlan: vi.fn(), handBack: vi.fn(), answerStep: vi.fn() }));
vi.mock("./api", () => api);
vi.mock("./planApi", () => planApi);
vi.mock("./filmApi", () => ({ films: async () => [] }));
vi.mock("./wikiApi", () => ({ pages: async () => [] }));
vi.mock("./caseApi", () => ({ cases: async () => [] }));
vi.mock("./runApi", () => ({ runs: () => new Promise(() => {}), onRun: async () => () => {} }));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({ isMaximized: async () => false }) }));
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset:${path}` }));
vi.mock("./usePeople");

const at = Date.now() - 60_000;
const by = (number: number, name: string, rest: Partial<Held> = {}): Held => ({ number, name, mine: number === 1, since: at, last: at, lost: false, ...rest });
const free = plan({ name: "sea", title: "The sea at night", shared: true });
const anas = plan({ name: "rain", title: "Rain", shared: true, held: by(2, "Ana") });
const note = { text: "Bench", status: "check", fix: "Moved it", app: "", window: "", at: "", clipSeconds: 0, problem: "", clip: "", frames: [], picture: "" };
const bench = { project: "Lantern", id: "bench", folder: "", unreadable: "", note } as unknown as Listed;

let shown: Plan[];
let changed: () => void;
/** The app writes the plans again, and says so. */
const now = (...plans: Plan[]) => {
  shown = plans;
  act(() => changed());
};

beforeEach(() => {
  localStorage.clear();
  for (const command of [...Object.values(api), ...Object.values(planApi)]) command.mockReset().mockResolvedValue(undefined);
  const settings = { shortcut: "Alt+Q", seconds: 10, paused: false, apps: [{ exe: "a.exe", project: "Lantern" }], names: {} };
  const problems = { recordingProblem: "", settingsProblem: "", shortcutProblem: "" };
  api.overview.mockResolvedValue({ settings, folder: "", recording: null, waitingFor: null, secondsRange: [3, 30], running: [], update: { stage: "idle" }, ...problems });
  api.notes.mockResolvedValue([bench]);
  api.fixedNotes.mockResolvedValue([]);
  api.onChanged.mockImplementation(async (then: () => void) => {
    changed = then;
    return () => {};
  });
  planApi.plans.mockImplementation(async () => shown);
  planApi.startPlan.mockResolvedValue(true);
  Element.prototype.scrollIntoView = vi.fn();
});
afterEach(cleanup);

/** At a plan, or at Home without one. */
async function open(name: string, ...plans: Plan[]) {
  shown = plans;
  const user = userEvent.setup();
  render(<Notebook />);
  if (!name) await screen.findByRole("navigation");
  else {
    await goTo(user, "Test plans");
    await user.click(screen.getByRole("button", { name: new RegExp(`^${name}`) }));
  }
  return user;
}
const title = () => screen.getByRole("main").querySelector("h1")?.textContent;
/** What's behind the three dots. */
async function behind(user: UserEvent) {
  await user.click(screen.getByRole("button", { name: "More" }));
  const words = [...document.querySelectorAll(".more .menu button")].map((it) => it.textContent?.trim());
  await user.keyboard("{Escape}");
  return words;
}

it("shows its first page again for a plan that nobody is on, and starts it for you", async () => {
  const user = await open("The sea at night", free);
  expect(screen.getByText("Starting it locks it for the others.")).toBeTruthy();
  expect(await behind(user)).not.toContain("Hand it back");
  planApi.goToStep.mockClear();
  planApi.startPlan.mockResolvedValueOnce(false);
  await user.keyboard("{Enter}");
  // Ana was quicker.
  expect(planApi.startPlan).toHaveBeenCalledWith(free, undefined);
  expect(planApi.goToStep).not.toHaveBeenCalled();
  await user.keyboard("{Enter}");
  await waitFor(() => expect(planApi.goToStep).toHaveBeenCalledWith(free, "Build it"));
  now({ ...free, held: by(1, "Bogdan") });
  await waitFor(() => expect(title()).toBe("Build it"));
  await more(user, "Hand it back");
  expect(planApi.handBack).toHaveBeenCalled();
});

it("turns into the page about who is on it when somebody takes it over, and back", async () => {
  await open("The sea at night", { ...free, held: by(1, "Bogdan") });
  expect(title()).toBe("Build it");
  now({ ...free, held: by(2, "Ana", { lost: true }) });
  await waitFor(() => expect(title()).toBe("Ana took over this plan"));
  expect(screen.getByText("Your answers are still in it.")).toBeTruthy();
  now(free);
  await waitFor(() => expect(screen.getByText("Starting it locks it for the others.")).toBeTruthy());
});

it("has a lock in the list, and Home goes on with a free plan", async () => {
  const user = await open("", anas, free);
  expect(within(screen.getByRole("main")).getByRole("button", { name: "Go on with the test plan The sea at night" })).toBeTruthy();
  now(anas);
  await waitFor(() => expect(screen.queryByRole("button", { name: /^Go on/ })).toBeNull());
  await goTo(user, "Test plans");
  expect(document.querySelector('.plans-page [title="Ana is on it"]')?.closest("button")?.textContent).toContain("Rain");
});

it("leaves a note alone that somebody else is testing", async () => {
  const user = await open("", anas);
  await user.click(screen.getByRole("button", { name: "Check it" }));
  expect(title()).toBe("Bench");
  expect(document.querySelector(".tested-by")?.textContent).toBe("Ana is testing this, in Rain.");
  await user.keyboard("fw");
  expect(api.closeNote).not.toHaveBeenCalled();
  expect(screen.queryByRole("textbox")).toBeNull();
  await goTo(user, "Notes");
  await user.click(row("Bench"));
  expect(document.querySelector(".tested-by")).toBeTruthy();
  now(free);
  await waitFor(() => expect(document.querySelector(".tested-by")).toBeNull());
});
