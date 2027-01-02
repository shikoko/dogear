import { cleanup, render, screen } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Listed, Status, Target } from "./api";
import { Notebook } from "./Notebook";
import { goTo, inMenu as button, menu as sidebar, row, rows as cards, tab, wayBack } from "./testWays";
import type { Plan } from "./planApi";
import { plan } from "./testPlan";

const api = vi.hoisted(() => ({ overview: vi.fn(), notes: vi.fn(), fixedNotes: vi.fn(), nameProject: vi.fn(), onChanged: vi.fn() }));
const planApi = vi.hoisted(() => ({ plans: vi.fn(), goToStep: vi.fn(), addPlan: vi.fn() }));
vi.mock("./api", () => api);
vi.mock("./cloudApi", () => ({ cloudCopy: () => new Promise(() => {}), onCloudCopy: async () => () => {} }));
vi.mock("./planApi", () => planApi);
vi.mock("./filmApi", () => ({ films: async () => [] }));
vi.mock("./wikiApi", () => ({ pages: async () => [] }));
vi.mock("./caseApi", () => ({ cases: async () => [] }));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({ isMaximized: async () => false }) }));
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset:${path}` }));
vi.mock("./usePeople");

function note(project: string, text: string, status: Status = "new", window = ""): Listed {
  const empty = { fix: "", at: "", picture: "", clip: "", frames: [], clipSeconds: 0, problem: "" };
  return { project, id: text, folder: "", unreadable: "", note: { ...empty, app: `${project}.exe`, text, status, window, place: { level: "Town" } } };
}

let names: Record<string, string> = {};
let waitingFor: Target | null = null;

beforeEach(() => {
  names = {};
  waitingFor = null;
  localStorage.clear();
  for (const command of [...Object.values(api), ...Object.values(planApi)]) command.mockReset().mockResolvedValue(undefined);
  api.overview.mockImplementation(async () => {
    const apps = [{ exe: "editor.exe", project: "Editor" }];
    const problems = { recordingProblem: "", settingsProblem: "", shortcutProblem: "" };
    const settings = { shortcut: "Alt+Q", seconds: 10, paused: false, apps, names };
    return { settings, folder: "", recording: { exe: "editor.exe", title: "" }, waitingFor, secondsRange: [3, 30], running: [], update: { stage: "idle" }, ...problems };
  });
  api.fixedNotes.mockResolvedValue([]);
  api.onChanged.mockResolvedValue(() => {});
  api.nameProject.mockImplementation(async (project: string, name: string) => void (names = { [project]: name }));
  Element.prototype.scrollIntoView = vi.fn();
});
afterEach(cleanup);

async function open(notes: Listed[], plans: Plan[] = []) {
  api.notes.mockResolvedValue(notes);
  planApi.plans.mockResolvedValue(plans);
  const user = userEvent.setup();
  render(<Notebook />);
  await goTo(user, "Notes");
  return user;
}
const plansListed = () => [...document.querySelectorAll(".plans-page b")].map((it) => it.textContent);
const NOTES = [note("Editor", "Bench"), note("Paint", "Brush", "check"), note("Editor", "Lamp", "fixed")];

describe("the projects in the sidebar", () => {
  it("shows one project at a time, with its plans, and remembers it", async () => {
    const plans = [plan({ project: "Editor", title: "Rain" }), plan({ project: "Paint", title: "Layers", name: "layers" })];
    const user = await open(NOTES, plans);
    expect(cards()).toEqual(["Brush"]);
    expect(screen.getByText("Paint", { selector: ".note-row small span" })).toBeTruthy();
    expect(["Check this", "New", "Fixed"].map((it) => tab(it).querySelector("span")?.textContent)).toEqual(["1", "1", "1"]);
    await user.click(button("All projects"));
    expect(button(/^Paint/).textContent).toBe("Paint 1");
    await user.click(button("Editor"));
    expect(cards()).toEqual(["Bench"]);
    expect(document.querySelector(".note-row small")?.textContent).toBe("");
    expect(["Check this", "New", "Fixed"].map((it) => tab(it).querySelector("span")?.textContent)).toEqual(["0", "1", "1"]);
    await goTo(user, "Test plans");
    expect(plansListed()).toEqual(["Rain"]);

    cleanup();
    await open(NOTES, plans);
    expect(cards()).toEqual(["Bench"]);
  });

  it("stays at the same place when you choose another, at its list", async () => {
    const user = await open(NOTES, [plan({ project: "Editor", title: "Rain" }), plan({ project: "Paint", title: "Layers", name: "layers" })]);
    await goTo(user, "Test plans");
    await user.click(screen.getByRole("button", { name: /^Rain/ }));
    expect(wayBack()).toBe("Test plans");
    await user.click(button("All projects"));
    await user.click(button(/^Paint/));
    expect([plansListed(), wayBack()]).toEqual([["Layers"], undefined]);
    expect(button(/^Test plans/).getAttribute("aria-pressed")).toBe("true");
  });

  it("has nothing to choose with only one project, but its name", async () => {
    const user = await open([note("Editor", "Bench")]);
    expect(cards()).toEqual(["Bench"]);
    await user.click(button("Editor"));
    expect([...document.querySelectorAll(".project-switch .menu button")].map((it) => it.textContent?.trim())).toEqual(["Name this project"]);
  });

  it("closes the list again with Escape", async () => {
    const user = await open(NOTES);
    await user.click(button("All projects"));
    await user.keyboard("{Escape}");
    expect(sidebar().queryByRole("button", { name: /^Paint/ })).toBeNull();
  });

  it("shows the project you add a plan to", async () => {
    const user = await open(NOTES);
    await user.click(button("All projects"));
    await user.click(button(/^Paint/));
    await goTo(user, "Test plans");
    await user.click(screen.getByRole("button", { name: "Add a plan" }));
    expect(screen.getByLabelText<HTMLSelectElement>("Project").value).toBe("Paint");
    await user.selectOptions(screen.getByLabelText("Project"), "Editor");
    await user.type(screen.getByLabelText("The plan"), "1. Walk");
    const added = plan({ project: "Editor", title: "Walk" });
    planApi.addPlan.mockResolvedValue(added);
    planApi.plans.mockResolvedValue([added]);
    await user.click(screen.getByRole("button", { name: /^Add the plan/ }));
    expect(await screen.findByText("Walk", { selector: ".crumb b, .crumb h1" })).toBeTruthy();
    expect(wayBack()).toBe("Test plans");
    expect(button("Editor")).toBeTruthy();
  });
});

describe("naming a project", () => {
  async function name(user: UserEvent, now: string) {
    await user.click(button(now));
    await user.click(button("Name this project"));
  }
  const GAME = [note("Editor", "Bench", "new", "LanternTown (64-bit)")];

  it("suggests what its windows say, and shows the name everywhere", async () => {
    const user = await open(GAME);
    expect(screen.getByText("Recording Editor")).toBeTruthy();
    await name(user, "Editor");
    expect(screen.getByLabelText<HTMLInputElement>("The project's name").value).toBe("Lantern Town");
    await user.keyboard("{Enter}");
    expect(api.nameProject).toHaveBeenCalledWith("Editor", "Lantern Town");
    expect(await sidebar().findByRole("button", { name: "Lantern Town" })).toBeTruthy();
    expect(screen.getByText("Recording Lantern Town")).toBeTruthy();
    await user.click(row("Bench"));
    await user.click(screen.getByRole("button", { name: "Details" }));
    expect(screen.getAllByRole("definition")[0]?.textContent).toBe("Lantern Town");
  });

  it("waits for it to open by its new name", async () => {
    names = { Editor: "Lantern Town" };
    waitingFor = { exe: "editor.exe", title: "" };
    await open(GAME);
    expect(screen.getByText("Waiting for Lantern Town to open")).toBeTruthy();
  });

  it("keeps the old name without Enter, or if the new one is taken", async () => {
    const user = await open(GAME);
    await name(user, "Editor");
    await user.keyboard("{Escape}");
    expect(button("Editor")).toBeTruthy();
    api.nameProject.mockRejectedValue("There's another project called Paint.");
    await name(user, "Editor");
    await user.keyboard("Paint{Enter}");
    expect((await screen.findByRole("alert")).textContent).toContain("another project called Paint");
    expect(screen.getByLabelText<HTMLInputElement>("The project's name").value).toBe("Paint");
    await user.click(screen.getByRole("main"));
    expect(button("Editor")).toBeTruthy();
  });
});
