import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Plan, Step } from "./planApi";
import { StepFilm } from "./StepFilm";
import { part, plan, step } from "./testPlan";
import { TestRunPage } from "./TestRunPage";
import { ran, testRun } from "./testRuns";
import type { TestRun } from "./testRunApi";

const api = vi.hoisted(() => ({ printedInRun: vi.fn(), startTestRun: vi.fn(), stopTestRun: vi.fn() }));
vi.mock("./testRunApi", () => api);
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset:${path}` }));

const STEPS = [
  step("Stand at the bakery", { parts: [part("there", "", ["go bakery"]), part("do", "Wave")] }),
  step("Buy a loaf", { parts: [part("do", "", ["shop buy bread"]), part("check", "16", ["coins"])] }),
  step("Ask about the cat"),
  step("Light the lamps", { commands: ["lamps on"] }),
];
const planOf = (steps: Step[]) => plan({ sections: [{ name: "", about: "", steps }] });
const [onBack, onStep] = [vi.fn(), vi.fn()];
const change = (asked: Promise<void>) => asked.then(() => true);
const show = (run?: TestRun, rest: Partial<Plan> = {}) => render(<TestRunPage plan={{ ...planOf(STEPS), ...(run && { run }), ...rest }} change={change} onStep={onStep} />);
const row = (text: string) => screen.getByText(text).closest("li, button") as HTMLElement;

beforeEach(() => [api.startTestRun, api.stopTestRun].forEach((command) => command.mockResolvedValue(undefined)));
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

it("shows everything it will do before it starts, and never the command of a place", async () => {
  show();
  expect(screen.getByText(/does 3 of the 4 steps in Lantern and films each one\. The other one needs your hands\./)).toBeTruthy();
  expect(within(row("Stand at the bakery")).getByText("Goes there")).toBeTruthy();
  expect(within(row("Stand at the bakery")).getByText("It leaves out: Wave")).toBeTruthy();
  expect(screen.queryByText("go bakery")).toBeNull();
  expect(row("Buy a loaf").textContent).toContain("coinsshould say 16");
  expect(within(row("Ask about the cat")).getByText("Needs your hands")).toBeTruthy();
  await userEvent.keyboard("{Enter}");
  expect(api.startTestRun).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ name: planOf(STEPS).name }), ["go bakery", "shop buy bread", "coins", "lamps on"]);
});

it("can't be started without anything to do, or on someone else's plan", async () => {
  show(undefined, planOf([step("Ask about the cat")]));
  expect(screen.getByText(/They all need your hands/)).toBeTruthy();
  cleanup();
  show(undefined, { held: { number: 2, name: "Ana", mine: false, since: 0, last: 0, lost: false } });
  await userEvent.keyboard("{Enter}");
  expect(screen.queryByRole("button", { name: /Start the run/ })).toBeNull();
  expect(api.startTestRun).not.toHaveBeenCalled();
});

it("says where it is, and can be stopped", async () => {
  show(testRun([ran("Stand at the bakery")], { ended: "", on: "Buy a loaf" }));
  expect(screen.getByText(/at step 2 of 3\./)).toBeTruthy();
  expect(within(row("Light the lamps")).getByText("Comes later")).toBeTruthy();
  expect(row("Light the lamps").hasAttribute("disabled")).toBe(true);
  await userEvent.keyboard("{Enter}");
  await userEvent.click(screen.getByRole("button", { name: "Stop it" }));
  expect(api.stopTestRun).toHaveBeenCalledOnce();
  expect(onStep).not.toHaveBeenCalled();
});

it("says what didn't go right and where it ended, and never that something passed", async () => {
  const commands = [{ command: "shop buy bread", refused: "The shop is shut" }, { command: "coins", should: "16", said: "12", right: false }];
  show(testRun([ran("Stand at the bakery", { commands: [{ command: "go bakery", place: true, refused: "No such place" }] }), ran("Buy a loaf", { commands, wrong: 7 })], { cut: "closed" }));
  expect(screen.getByText("Something went wrong in 2 steps")).toBeTruthy();
  expect(screen.getByText("Lantern closed at step 2")).toBeTruthy();
  expect(screen.getByText("1 left for you")).toBeTruthy();
  for (const said of ["shop buy bread: The shop is shut", "It said 12, and should say 16", "7 errors in the log", "The app closed here"]) expect(row("Buy a loaf").textContent).toContain(said);
  expect(row("Stand at the bakery").textContent).toContain("It couldn't go there: No such place");
  expect(row("Buy a loaf").querySelector("img")?.getAttribute("src")).toBe("asset:/rain.run/Buy a loaf.jpg");
  expect(row("Buy a loaf").textContent).toContain("8 s");
  expect(within(row("Light the lamps")).getByText("It didn't get here")).toBeTruthy();
  expect(document.body.textContent).not.toMatch(/passed/i);
  await userEvent.click(row("Ask about the cat"));
  expect(onStep).toHaveBeenCalledWith(STEPS[2]);
  await userEvent.keyboard("{Enter}");
  expect(onStep).toHaveBeenLastCalledWith(STEPS[0]);
});

it("shows all of it again before another one, which takes the place of the last", async () => {
  show(testRun(STEPS.map((it) => ran(it.key))));
  await userEvent.click(screen.getByRole("button", { name: "Run it again" }));
  expect(api.startTestRun).not.toHaveBeenCalled();
  expect(screen.getByText(/The films of the last run go away\./)).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: "The films" }));
  expect(screen.getByText("The run is over")).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: "Run it again" }));
  await userEvent.click(screen.getByRole("button", { name: /Start the run/ }));
  expect(api.startTestRun).toHaveBeenCalledOnce();
});

it("shows a step's film and its errors, and the whole log if you ask", async () => {
  const error = { number: 3, text: "Error: no coins", error: true };
  const it = ran("Buy a loaf", { lines: 5, wrong: 1, errors: [error] });
  api.printedInRun.mockResolvedValue([{ number: 2, text: "Ana nods", error: false }, error]);
  render(<StepFilm plan={planOf(STEPS)} run={testRun([it])} ran={it} change={change} onAll={onBack} />);
  expect(document.querySelector("video")).toBeNull();
  await userEvent.click(screen.getByRole("button", { name: "Play the film" }));
  expect(document.querySelector("video")?.getAttribute("src")).toBe("asset:/rain.run/Buy a loaf.mp4");
  expect(screen.getByText("Error: no coins")).toBeTruthy();
  expect(screen.queryByText("Ana nods")).toBeNull();
  await userEvent.click(screen.getByRole("button", { name: "Show all" }));
  expect(screen.getByText("Ana nods")).toBeTruthy();
  expect(api.printedInRun).toHaveBeenCalledWith(expect.objectContaining({ name: planOf(STEPS).name }), "Buy a loaf");
  await userEvent.click(screen.getByRole("button", { name: "Show less" }));
  expect(screen.queryByText("Ana nods")).toBeNull();
});
