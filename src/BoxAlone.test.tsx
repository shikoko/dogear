import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Running } from "./api";
import type { Plan } from "./planApi";
import { StepBox } from "./StepBox";
import { part, plan, step } from "./testPlan";
import { ran, testRun } from "./testRuns";
import type { Live } from "./testRunApi";

const api = vi.hoisted(() => ({ startTestRun: vi.fn(), stopTestRun: vi.fn(), runLive: vi.fn(), onRunLive: vi.fn() }));
vi.mock("./testRunApi", () => api);
const plans = vi.hoisted(() => ({ answerStep: vi.fn(), planAfter: vi.fn() }));
vi.mock("./planApi", () => plans);

const RAIN = step("Rain", { parts: [part("do", "", ["weather rain"]), part("do", "Look up"), part("wait", "10 s"), part("do", "", ["fps on"])] });
const LANTERN: Running = { project: "Lantern", version: "", takesYouThere: true, runsCommands: ["weather", "fps", "story"] };
const onClose = vi.fn();
const first: Plan = plan({ begun: true, on: "Rain", answers: {}, sections: [{ name: "", about: "", steps: [RAIN, step("Look around")] }] });
let now: Plan;
let tell: () => void = () => {};

function Box() {
  const [shown, setShown] = useState(now);
  tell = () => setShown(now);
  return <StepBox plan={shown} checks={null} version="" shortcut="Alt+A" running={[LANTERN]} draft={undefined} onDraft={() => {}} fresh={false} onChanged={async () => setShown(now)} onClose={onClose} />;
}

beforeEach(() => {
  now = first;
  Element.prototype.scrollIntoView = vi.fn();
  for (const command of [...Object.values(api), ...Object.values(plans)]) command.mockResolvedValue(undefined);
  api.onRunLive.mockResolvedValue(() => {});
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

it("shows first what Dogear will do, and starts with Enter", async () => {
  render(<Box />);
  await userEvent.keyboard("a");
  expect(screen.getByText("Dogear does this step")).toBeTruthy();
  expect(screen.getByText("Look up").closest(".part")?.className).toContain("is-yours");
  expect(screen.queryByText("Run without you")).toBeNull();
  // The step's own keys do nothing now.
  await userEvent.keyboard("w1");
  expect(api.startTestRun).not.toHaveBeenCalled();
  await userEvent.keyboard("{Escape}");
  expect(screen.queryByText("Dogear does this step")).toBeNull();
  expect(onClose).not.toHaveBeenCalled();
  await userEvent.keyboard("a{Enter}");
  expect(api.startTestRun).toHaveBeenCalledExactlyOnceWith(expect.anything(), ["story keep", "weather rain", "fps on", "story back"], "Rain", true);
  expect(plans.answerStep).not.toHaveBeenCalled();
});

it("shows how it goes, and then that it's over", async () => {
  const live: Live = { project: first.project, name: first.name, step: "Rain", commands: [{ command: "weather rain" }], at: 2, of: 3, waited: 0, now: { command: "", place: false, until: new Date(Date.now() + 9500).toISOString() } };
  api.runLive.mockResolvedValue(live);
  now = { ...first, run: testRun([], { ended: "", on: "Rain", of: ["Rain"], part: true }) };
  render(<Box />);
  expect(await screen.findByText("2 of 3")).toBeTruthy();
  expect(screen.getAllByText("10 s left")).toHaveLength(2);
  expect(screen.getByText("weather rain").closest("button")?.className).toContain("is-worked");
  expect(screen.getByText("fps on").closest("button")?.className).not.toContain("is-");
  // It's the app that has the keyboard.
  await userEvent.keyboard("{Enter}");
  await userEvent.click(screen.getByRole("button", { name: /Stop it/ }));
  expect(api.stopTestRun).toHaveBeenCalledOnce();
  now = { ...first, run: testRun([ran("Rain", { commands: [{ command: "weather rain" }, { command: "fps on" }] })], { of: ["Rain"], part: true }) };
  act(() => tell());
  expect(screen.getByText("Dogear is done with this step")).toBeTruthy();
  expect(screen.getByText("Left for you").parentElement?.textContent).toContain("Look up");
  expect(plans.answerStep).not.toHaveBeenCalled();
  await userEvent.keyboard("{Enter}");
  expect(plans.answerStep).toHaveBeenCalledOnce();
});

it("says why it can't start, and stays there", async () => {
  api.startTestRun.mockRejectedValueOnce("Lantern couldn't keep your story safe: The town isn't open.");
  render(<Box />);
  await userEvent.keyboard("a{Enter}");
  expect(screen.getByRole("alert").textContent).toContain("couldn't keep your story safe");
  expect(screen.getByText("Dogear does this step")).toBeTruthy();
});
