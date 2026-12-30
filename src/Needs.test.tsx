import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { needsOf } from "./lib/needs";
import { PlanPage } from "./PlanPage";
import type { Found, Runs } from "./runApi";
import { StepBox } from "./StepBox";
import { needs, part, plan, run, runs, step } from "./testPlan";

const api = vi.hoisted(() => ({ runsOf: vi.fn(), runCommand: vi.fn(), lookAtNeeds: vi.fn(), onRun: vi.fn() }));
vi.mock("./runApi", () => api);
vi.mock("./planApi", () => ({ answerStep: vi.fn(), goToStep: vi.fn() }));
vi.mock("./api", () => ({ onChanged: async () => () => {} }));

const [GET, BUILD] = ["git pull", "npm run build"];
const unreal = needs("closed", "Unreal", "UnrealEditor.exe");
const branch = needs("branch", "feature/rain");
const build = step("Pull and build", { parts: [part("run", "", [GET]), unreal, branch, part("run", "", [BUILD]), part("see", "it's ready")] });
const given = plan({ sections: [{ name: "", about: "", steps: [build, step("Walk")] }], on: build.key });
const OPEN = { met: false, words: "Unreal is still open. Close it first." };
const CLOSED = { met: true, words: "Unreal is closed." };
const ON = { met: true, words: "The code is on feature/rain." };

let now: Runs;
let found: Found[];

beforeEach(() => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  now = runs({ runs: [run(build.key, GET)] });
  found = [OPEN, ON];
  for (const command of Object.values(api)) command.mockReset().mockResolvedValue(undefined);
  api.runsOf.mockImplementation(async () => structuredClone(now));
  api.onRun.mockResolvedValue(() => {});
  api.lookAtNeeds.mockImplementation(async () => found);
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const settle = (time = 0) => act(async () => void (await vi.advanceTimersByTimeAsync(time)));

async function openPage() {
  const change = async (asked: Promise<void>) => asked.then(() => true, () => false);
  render(<PlanPage plan={given} others={[]} notes={[]} running={[]} change={change} onNext={vi.fn()} onPlan={vi.fn()} onNote={vi.fn()} />);
  await settle();
  return userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
}

async function openBox() {
  const props = { checks: null, running: [], version: "", shortcut: "Alt+A", draft: undefined, fresh: true, onDraft: vi.fn(), onChanged: async () => {}, onClose: vi.fn() };
  render(<StepBox plan={given} {...props} />);
  await settle();
  return userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
}

describe("what a command needs", () => {
  it("is all that's written above it", () => {
    expect([needsOf(build, GET), needsOf(build, BUILD), needsOf(build, "gone")]).toEqual([[], [unreal.need, branch.need], []]);
    const twice = step("Build", { parts: [part("run", "", [BUILD]), unreal, part("run", "", [BUILD])] });
    expect(needsOf(twice, BUILD)).toEqual([unreal.need]);
  });

  it("is said before you run it, and again once it changes", async () => {
    await openPage();
    expect(api.lookAtNeeds).toHaveBeenCalledWith("Lantern", [unreal.need, branch.need]);
    expect(screen.getByText("Before you run it")).toBeTruthy();
    expect([screen.getByText(OPEN.words), screen.getByText(ON.words)].map((it) => it.closest("p")?.className)).toEqual(["need is-missing", "need is-met"]);
    found = [CLOSED, ON];
    await settle(1100);
    expect(screen.queryByText(OPEN.words)).toBeNull();
    expect(screen.getByText(CLOSED.words)).toBeTruthy();
  });

  it("keeps the command from starting, and says why until it's so", async () => {
    const user = await openPage();
    await user.keyboard("r");
    await settle();
    expect(api.runCommand).not.toHaveBeenCalled();
    expect(screen.getByRole("alert").textContent).toBe(`It didn't start. ${OPEN.words}`);
    found = [CLOSED, ON];
    await settle(1100);
    expect(screen.queryByRole("alert")).toBeNull();
    await user.click(screen.getByRole("button", { name: `Run ${BUILD}` }));
    await settle();
    expect(api.runCommand).toHaveBeenCalledExactlyOnceWith(expect.anything(), build.key, BUILD);
  });

  it("is looked at when you press, and not only every second", async () => {
    const user = await openPage();
    found = [CLOSED, ON];
    await user.keyboard("r");
    await settle();
    expect(api.runCommand).toHaveBeenCalledOnce();
  });

  it("doesn't matter for a command above it", async () => {
    now = runs();
    const user = await openPage();
    await user.keyboard("r");
    await settle();
    expect(api.runCommand).toHaveBeenCalledExactlyOnceWith(expect.anything(), build.key, GET);
  });

  it("isn't looked at once the command has run, until you press it again", async () => {
    now = runs({ runs: [run(build.key, GET), run(build.key, BUILD, { number: 2 })] });
    const user = await openPage();
    api.lookAtNeeds.mockClear();
    await settle(3000);
    expect(api.lookAtNeeds).not.toHaveBeenCalled();
    expect(screen.getByText("Unreal has to be closed.").closest("p")?.className).toBe("need");
    await user.click(screen.getByRole("button", { name: `Run ${BUILD} again` }));
    await settle();
    expect(api.runCommand).not.toHaveBeenCalled();
    expect(screen.getByRole("alert").textContent).toContain(OPEN.words);
  });

  it("can be something that only you can look at", async () => {
    const parts = [part("needs", "the moon is full"), part("run", "", [BUILD])];
    const own = plan({ sections: [{ name: "", about: "", steps: [step("Build", { parts })] }], on: "Build" });
    render(<PlanPage plan={own} others={[]} notes={[]} running={[]} change={vi.fn()} onNext={vi.fn()} onPlan={vi.fn()} onNote={vi.fn()} />);
    await settle();
    expect(screen.getByText("The moon is full")).toBeTruthy();
    expect(api.lookAtNeeds).not.toHaveBeenCalled();
  });
});

describe("in the small box", () => {
  it("is above the command, and R says why it didn't start", async () => {
    const user = await openBox();
    expect(screen.getByText(OPEN.words)).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
    await user.keyboard("r");
    await settle();
    expect(api.runCommand).not.toHaveBeenCalled();
    expect(screen.getByRole("alert").textContent).toBe(`It didn't start. ${OPEN.words}`);
    found = [CLOSED, ON];
    await settle(1100);
    expect(screen.queryByRole("alert")).toBeNull();
    await user.keyboard("r");
    await settle();
    expect(api.runCommand).toHaveBeenCalledOnce();
  });

  it("goes once the command has started", async () => {
    now = runs({ running: BUILD, runs: [run(build.key, GET), run(build.key, BUILD, { number: 2, state: "running" })] });
    await openBox();
    expect(screen.queryByText(/Unreal/)).toBeNull();
  });
});
