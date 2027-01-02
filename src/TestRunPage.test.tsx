import { act, cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Running } from "./api";
import type { Plan, Step } from "./planApi";
import { StepFilm } from "./StepFilm";
import { part, plan, step } from "./testPlan";
import { TestRunPage } from "./TestRunPage";
import { WayBack } from "./useBack";
import { ran, testRun } from "./testRuns";
import type { TestRun } from "./testRunApi";

const api = vi.hoisted(() => ({ printedInRun: vi.fn(), startTestRun: vi.fn(), stopTestRun: vi.fn(), runLive: vi.fn(), onRunLive: vi.fn() }));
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
const LANTERN: Running = { project: "Lantern", version: "", takesYouThere: true, runsCommands: ["go", "shop", "coins", "lamps", "story"] };
const show = (run?: TestRun, rest: Partial<Plan> = {}, running = [LANTERN]) => render(<TestRunPage plan={{ ...planOf(STEPS), ...(run && { run }), ...rest }} running={running} change={change} onStep={onStep} />);
const panel = (name: string) => screen.getByRole("heading", { name }).closest("section") as HTMLElement;
const row = (text: string) => screen.getByText(text).closest("li, button") as HTMLElement;

beforeEach(() => {
  [api.startTestRun, api.stopTestRun].forEach((command) => command.mockResolvedValue(undefined));
  api.runLive.mockResolvedValue(null);
  api.onRunLive.mockResolvedValue(() => {});
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

it("shows everything it will do before it starts, and never the command of a place", async () => {
  show();
  expect(screen.getByText("Nothing has started.")).toBeTruthy();
  expect(within(panel("Dogear does all of it 2")).getAllByRole("listitem")).toHaveLength(2);
  expect(panel("Dogear does a part, and the rest is yours 1").textContent).toContain("Stand at the bakery");
  expect(panel("Only you can do it 1").textContent).toContain("Ask about the cat");
  expect(within(row("Stand at the bakery")).getByText("Goes there")).toBeTruthy();
  expect(within(row("Stand at the bakery")).getByText("Yours: Wave")).toBeTruthy();
  expect(screen.queryByText("go bakery")).toBeNull();
  expect(row("Your story stays as it is.").textContent).toContain("story keep before the first step, and story back after the last");
  expect(row("Buy a loaf").textContent).toContain("coinsshould say 16");
  await userEvent.keyboard("{Enter}");
  expect(api.startTestRun).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ name: planOf(STEPS).name }), ["story keep", "go bakery", "shop buy bread", "coins", "lamps on", "story back"]);
});

it("says what the app doesn't run, and leaves it out", async () => {
  show(undefined, planOf([step("Numbers", { parts: [part("do", "Turn them on", ["fps on"]), part("do", "", ["lamps on"]), part("do", "Turn them off", ["fps on"])] }), step("Only the numbers", { commands: ["fps on"] })]));
  expect(row("Numbers").textContent).toBe("NumbersYours: Turn them on (fps on), Turn them off (fps on)Lantern doesn't run fps on for Dogear.lamps on");
  expect(panel("Only you can do it 1").textContent).toContain("Only the numbersLantern doesn't run fps on for Dogear.");
  expect(screen.getByText(/Every step needs your hands too/)).toBeTruthy();
  await userEvent.keyboard("{Enter}");
  expect(api.startTestRun).toHaveBeenCalledExactlyOnceWith(expect.anything(), ["story keep", "lamps on", "story back"]);
});

it("waits for the app to be open", async () => {
  show(undefined, {}, []);
  expect(screen.getByText("Open Lantern first.")).toBeTruthy();
  expect(screen.getByRole("button", { name: /Start the run/ }).hasAttribute("disabled")).toBe(true);
  await userEvent.keyboard("{Enter}");
  expect(api.startTestRun).not.toHaveBeenCalled();
});

it("says which step you're still at, if you came from one", () => {
  const its = <TestRunPage plan={{ ...planOf(STEPS), begun: true, on: "Buy a loaf" }} running={[LANTERN]} change={change} onStep={onStep} />;
  render(<WayBack value={{ to: "Lamps", is: "plan", onBack }}>{its}</WayBack>);
  expect(screen.getByText(/You're still at step 2, and your answers stay as they are\./)).toBeTruthy();
  screen.getByRole("button", { name: "Step 2" }).click();
  expect(onBack).toHaveBeenCalledOnce();
});

it("can't be started without anything to do, or on someone else's plan", async () => {
  show(undefined, planOf([step("Ask about the cat")]));
  expect(screen.getByText(/Every step needs your hands/)).toBeTruthy();
  expect(screen.queryByRole("button", { name: /Start the run/ })).toBeNull();
  cleanup();
  show(undefined, { held: { number: 2, name: "Ana", mine: false, since: 0, last: 0, lost: false } });
  await userEvent.keyboard("{Enter}");
  expect(screen.queryByRole("button", { name: /Start the run/ })).toBeNull();
  expect(api.startTestRun).not.toHaveBeenCalled();
});

it("says at the step what it's doing there right now", async () => {
  const its = planOf(STEPS);
  api.runLive.mockResolvedValue({ project: its.project, name: its.name, step: "Buy a loaf", commands: [], at: 1, of: 2, waited: 0, now: { command: "shop buy bread", place: false, until: null } });
  show(testRun([ran("Stand at the bakery")], { ended: "", on: "Buy a loaf" }));
  expect(await within(row("Buy a loaf")).findByText("shop buy bread")).toBeTruthy();
  expect(row("Buy a loaf").textContent).toContain("1 of 2");
});

it("says what's left of a step that it did, until you've said how that went", () => {
  const run = testRun([ran("Stand at the bakery", { commands: [{ command: "go bakery", place: true }] }), ran("Light the lamps", { commands: [{ command: "lamps on" }] })], { of: ["Stand at the bakery", "Light the lamps"] });
  show(run);
  expect(row("Stand at the bakery").textContent).toContain("Left for you: Wave");
  expect(row("Light the lamps").textContent).not.toContain("Left for you");
  expect(screen.getByText("A part of 1 step is left for you")).toBeTruthy();
  expect(screen.getByText(/^Dogear never says that a step is fine/)).toBeTruthy();
  cleanup();
  show(run, { answers: Object.fromEntries(STEPS.map((it) => [it.key, { verdict: "done" as const }])) });
  expect(row("Stand at the bakery").textContent).not.toContain("Left for you");
  expect(screen.queryByText(/^Dogear never says that a step is fine/)).toBeNull();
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
  expect(within(panel("Left for you 1")).getByText("Ask about the cat")).toBeTruthy();
  for (const said of ["shop buy bread: The shop is shut", "It said 12, and should say 16", "7 errors in the log", "The app closed here"]) expect(row("Buy a loaf").textContent).toContain(said);
  expect(row("Stand at the bakery").textContent).toContain("It couldn't go there: No such place");
  expect(row("Buy a loaf").querySelector("img")?.getAttribute("src")).toBe("asset:/rain.run/Buy a loaf.jpg");
  expect(row("Buy a loaf").textContent).toContain("8 s");
  expect(within(row("Light the lamps")).getByText("It didn't get here")).toBeTruthy();
  expect(document.body.textContent).not.toMatch(/passed/i);
  await userEvent.click(within(row("Ask about the cat")).getByRole("button", { name: "Go to the step" }));
  expect(onStep).toHaveBeenCalledWith(STEPS[2]);
  await userEvent.keyboard("{Enter}");
  expect(onStep).toHaveBeenLastCalledWith(STEPS[0]);
});

it("tells a run of one step from what was there before it", () => {
  const steps = [ran("Stand at the bakery", { version: "0.5.1" }), ran("Buy a loaf", { left: ["fps on", "fps on"] })];
  show(testRun(steps, { of: ["Buy a loaf"], part: true }));
  expect(screen.getByText("1 step ran")).toBeTruthy();
  expect(row("Buy a loaf").textContent).toContain("Left out: fps on");
  expect(row("Stand at the bakery").querySelector("img")).toBeTruthy();
  expect(panel("Not run yet 1").textContent).toContain("Light the lamps");
  expect(screen.queryByText("Ask about the cat")).toBeNull();
  expect(screen.getByRole("button", { name: "Run the whole plan" })).toBeTruthy();
});

it("shows all of it again before another one, which takes the place of the last", async () => {
  show(testRun(STEPS.map((it) => ran(it.key))));
  await userEvent.click(screen.getByRole("button", { name: "Run it again" }));
  expect(api.startTestRun).not.toHaveBeenCalled();
  expect(screen.getByText(/The films of the last run go away when you start\./)).toBeTruthy();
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

it("asks once for everything that the steps change, and only starts after a yes", async () => {
  const sure = "This starts the bread quest over. Is that fine?";
  const steps = [
    step("Start over", { sure, commands: ["shop reset"] }),
    step("Buy a loaf", { sure, parts: [{ ...part("repeat", "", ["shop buy bread"]), times: 3 }] }),
    step("Light the lamps", { sure: "This empties your bag. Is that fine?", commands: ["lamps on"] }),
    // Dogear does nothing there, so it asks nothing.
    step("Ask about the cat", { sure: "Really?" }),
  ];
  show(undefined, planOf(steps));
  await userEvent.keyboard("{Enter}");
  const asks = panel("Before it starts");
  expect(within(asks).getAllByRole("listitem").map((it) => it.textContent)).toEqual([`${sure}Start over, Buy a loaf`, "This empties your bag. Is that fine?Light the lamps"]);
  // Enter is no answer.
  await userEvent.keyboard("{Enter}");
  await userEvent.keyboard("n");
  expect(screen.queryByText("Before it starts")).toBeNull();
  expect(api.startTestRun).not.toHaveBeenCalled();
  await userEvent.click(screen.getByRole("button", { name: /Start the run/ }));
  await userEvent.click(screen.getByRole("button", { name: /Yes, start it/ }));
  expect(api.startTestRun).toHaveBeenCalledExactlyOnceWith(expect.anything(), ["story keep", sure, "shop reset", sure, "shop buy bread (3 times)", "This empties your bag. Is that fine?", "lamps on", "story back"]);
});

it("asks first if the app can't keep your story safe", async () => {
  const old = { ...LANTERN, runsCommands: ["lamps"] };
  show(undefined, planOf([STEPS[3] as Step]), [old]);
  expect(screen.getByText("This version can't keep your story safe.")).toBeTruthy();
  await userEvent.keyboard("{Enter}");
  const sure = "This version can't keep your story safe, so what the run changes stays changed. Start it anyway?";
  expect(within(panel("Before it starts")).getByRole("listitem").textContent).toBe(sure);
  expect(api.startTestRun).not.toHaveBeenCalled();
  await userEvent.keyboard("y");
  expect(api.startTestRun).toHaveBeenCalledExactlyOnceWith(expect.anything(), [sure, "lamps on"]);
});

it("can only be started once, while the app puts your story aside", async () => {
  let keeps = () => {};
  api.startTestRun.mockReturnValueOnce(new Promise<void>((done) => (keeps = done)));
  show();
  await userEvent.keyboard("{Enter}{Enter}");
  expect(api.startTestRun).toHaveBeenCalledOnce();
  expect(screen.getByRole("button", { name: /Start the run/ }).hasAttribute("disabled")).toBe(true);
  await act(async () => keeps());
  expect(screen.getByRole("button", { name: /Start the run/ }).hasAttribute("disabled")).toBe(false);
});

it("says that your story is coming back once the steps are done", () => {
  show(testRun([ran("Stand at the bakery")], { ended: "", on: "Light the lamps", back: true }));
  expect(screen.getByRole("heading", { level: 1, name: "Your story is coming back" })).toBeTruthy();
  expect(screen.getByText("The steps are over. Leave Lantern open until your story is there.")).toBeTruthy();
  // It was stopped before that one.
  expect(within(row("Light the lamps")).getByText("It didn't get here")).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Stop it" })).toBeNull();
});

it("says what was written down, and how fast it ran", () => {
  const commands = [{ command: "coins", said: "16", written: true }, { command: "shop buy bread", times: 2, refused: "No bread" }, { command: "shop is open", waited: 120, refused: "It still said no." }];
  const it = ran("Buy a loaf", { commands, speed: { usual: 58.4, lowest: 31 } });
  show(testRun([it]));
  const said = row("Buy a loaf").textContent;
  for (const words of ["58 fps, 31 at the slowest", "coins: 16", "shop buy bread: it worked 2 times, and then: No bread", "shop is open: It still said no."]) expect(said).toContain(words);
  cleanup();
  render(<StepFilm plan={planOf(STEPS)} run={testRun([it])} ran={it} change={change} onAll={onBack} />);
  expect(screen.getByText("58 fps, 31 at the slowest")).toBeTruthy();
});
