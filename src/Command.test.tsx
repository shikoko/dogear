import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Running } from "./api";
import { Refused } from "./lib/refused";
import { StepWords } from "./StepWords";
import { NO_NEEDS, part, plan, step } from "./testPlan";

const api = vi.hoisted(() => ({ runInApp: vi.fn() }));
vi.mock("./api", () => api);
const backToApp = vi.hoisted(() => vi.fn());
vi.mock("./planApi", () => ({ backToApp }));

const writeText = vi.fn<(text: string) => Promise<void>>();
const parts = [part("do", "sit on the bench", ["sit near"]), part("do", "send them away", ["send baker back"]), part("do", "count the lamps", ["lamps count"])];
const baker = step("Go to the baker", { parts });
const lantern = { project: "Lantern", version: "", runsCommands: ["sit", "send"] };
const button = (name: string) => screen.getByRole("button", { name });

beforeEach(() => {
  for (const command of [api.runInApp, backToApp, writeText]) command.mockReset().mockResolvedValue(undefined);
});
afterEach(cleanup);

function words(running: Running[], shown = baker) {
  const nothing = () => {};
  const shows = plan({ on: shown.key, sections: [{ name: "", about: "", steps: [shown] }] });
  const about = { notes: [], made: [], checks: undefined, runs: null, needs: NO_NEEDS, keys: true };
  return <StepWords plan={shows} step={shown} running={running} {...about} change={async () => true} onRun={nothing} onNote={nothing} onStep={nothing} />;
}
function open(running: Running[] = [lantern], shown = baker) {
  const user = userEvent.setup();
  Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
  return { user, ...render(words(running, shown)) };
}

it("runs a command in the app with a click, one after another", async () => {
  let finish = () => {};
  api.runInApp.mockReturnValueOnce(new Promise<void>((done) => (finish = done)));
  const { user } = open();
  await user.click(button("Run sit near in the app"));
  await user.click(button("Run send baker back in the app"));
  await user.click(button("Running sit near"));
  expect(api.runInApp.mock.calls).toEqual([["Lantern", "sit near"]]);
  finish();
  expect(await screen.findByRole("button", { name: "send baker back worked" })).toBeTruthy();
  expect(api.runInApp.mock.calls).toEqual([["Lantern", "sit near"], ["Lantern", "send baker back"]]);
  await user.click(button("sit near worked"));
  expect(api.runInApp).toHaveBeenCalledTimes(3);
  expect(writeText).not.toHaveBeenCalled();
});

it("says under the command why the app couldn't, until you click it again", async () => {
  api.runInApp.mockRejectedValueOnce("Lantern couldn't run \"sit near\": There's no bench here.");
  const { user } = open();
  await user.click(button("Run sit near in the app"));
  const why = await screen.findByRole("alert");
  expect(why.textContent).toContain("There's no bench here.");
  expect(why.closest("li")?.textContent).toContain("Sit on the bench");
  // Another one that worked doesn't take it away.
  await user.click(button("Run send baker back in the app"));
  await screen.findByRole("button", { name: "send baker back worked" });
  expect(screen.getByRole("alert")).toBe(why);
  await user.click(button("Run sit near in the app"));
  await screen.findByRole("button", { name: "sit near worked" });
  expect(screen.queryByRole("alert")).toBeNull();
});

it("copies a command that the app doesn't run, and all of them once it's closed", async () => {
  const { user, rerender } = open();
  await user.click(button("Copy lamps count"));
  expect(writeText).toHaveBeenCalledWith("lamps count");
  rerender(words([]));
  await user.click(button("Copy sit near"));
  expect(writeText).toHaveBeenCalledWith("sit near");
  expect(api.runInApp).not.toHaveBeenCalled();
  // The notebook stays in front.
  expect(backToApp).not.toHaveBeenCalled();
});

it("copies a command that the app refuses, and says so under it until something else is copied", async () => {
  const why = "Lantern couldn't run \"sit near\": It only works in the console.";
  api.runInApp.mockRejectedValueOnce(new Refused(why));
  const { user } = open();
  await user.click(button("Run sit near in the app"));
  await screen.findByRole("button", { name: "Copied sit near" });
  expect(writeText.mock.calls).toEqual([["sit near"]]);
  expect(screen.getByRole("alert").textContent).toBe(`${why} The command is copied, so you can paste it.`);
  await user.click(button("Copy lamps count"));
  await screen.findByRole("button", { name: "Copied lamps count" });
  expect(screen.getByRole("alert").textContent).toBe(why);
  expect(button("Run sit near in the app")).toBeTruthy();
  // The notebook stays in front.
  expect(backToApp).not.toHaveBeenCalled();
});

it("runs the commands of a step without lines, but never a commit's message", async () => {
  const { user } = open([lantern], step("Sit down", { commands: ["sit near", "sit far"] }));
  await user.click(button("Run sit far in the app"));
  expect(api.runInApp.mock.calls).toEqual([["Lantern", "sit far"]]);
  cleanup();
  open([lantern], step("Commit it", { parts: [part("message", "", ["Sit on the nearest bench"])] }));
  expect(button("Copy Sit on the nearest bench")).toBeTruthy();
});

it("asks before it starts something over, and then tells the app that you said yes", async () => {
  const mill = { ...lantern, runsCommands: ["mill", "sit"] };
  const { user } = open([mill], step("Start over", { sure: "This starts the mill's quest over. Is that fine?", parts: [part("do", "", ["mill reset"]), part("do", "", ["sit near"])] }));
  await user.click(button("Run mill reset in the app"));
  expect(screen.getByRole("alert").textContent).toContain("This starts the mill's quest over. Is that fine?");
  await user.keyboard("n");
  expect(screen.queryByRole("alert")).toBeNull();
  expect(api.runInApp).not.toHaveBeenCalled();
  await user.click(button("Run mill reset in the app"));
  await user.keyboard("y");
  expect(await screen.findByRole("button", { name: "mill reset worked" })).toBeTruthy();
  await user.click(button("Run sit near in the app"));
  expect(api.runInApp.mock.calls).toEqual([["Lantern", "mill reset", true], ["Lantern", "sit near"]]);
  // It asks each time.
  await user.click(button("mill reset worked"));
  expect(screen.getByRole("button", { name: "Yes" })).toBeTruthy();
  expect(api.runInApp).toHaveBeenCalledTimes(2);
});

it("only copies what starts something over if the app doesn't run it", async () => {
  const { user } = open([lantern], step("Start over", { commands: ["mill reset"] }));
  await user.click(button("Copy mill reset"));
  expect(writeText).toHaveBeenCalledWith("mill reset");
  expect(screen.queryByRole("alert")).toBeNull();
});
