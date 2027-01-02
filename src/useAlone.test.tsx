import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { AloneBar, AloneHere } from "./AloneHere";
import type { Running } from "./api";
import type { Step } from "./planApi";
import { part, plan, step } from "./testPlan";
import { testRun } from "./testRuns";
import type { TestRun } from "./testRunApi";
import { useAlone } from "./useAlone";

const api = vi.hoisted(() => ({ startTestRun: vi.fn(), stopTestRun: vi.fn() }));
vi.mock("./testRunApi", () => api);

const RAIN = step("Rain", { parts: [part("do", "Turn on the numbers", ["fps on"]), part("do", "", ["weather rain"]), part("do", "Look up")] });
const LANTERN: Running = { project: "Lantern", version: "", takesYouThere: true, runsCommands: ["weather", "story"] };

function Page({ at = RAIN, running = [LANTERN], run }: { at?: Step; running?: Running[]; run?: TestRun }) {
  const its = { ...plan({ sections: [{ name: "", about: "", steps: [RAIN, step("Look around")] }] }), ...(run && { run }) };
  const { alone, ask } = useAlone(its, at, running, (asked) => asked.then(() => true));
  return (
    <>
      {ask && <button onClick={ask}>Ask</button>}
      {alone && <AloneHere alone={alone} app="Lantern" />}
      {alone && <AloneBar alone={alone} />}
    </>
  );
}

beforeEach(() => [api.startTestRun, api.stopTestRun].forEach((command) => command.mockResolvedValue(undefined)));
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

it("says what it will do, and starts only this step", async () => {
  render(<Page />);
  await userEvent.keyboard("{Enter}");
  await userEvent.click(screen.getByRole("button", { name: "Ask" }));
  expect(api.startTestRun).not.toHaveBeenCalled();
  expect(screen.getByRole("status").textContent).toBe("Press Start, and it goes through these lines in Lantern and films them. Your story stays as it is: Dogear gives story keep first, and story back at the end.");
  expect(document.body.textContent).toContain("Lantern doesn't run fps on for Dogear.");
  await userEvent.keyboard("{Enter}");
  expect(api.startTestRun).toHaveBeenCalledExactlyOnceWith(expect.anything(), ["story keep", "weather rain", "story back"], "Rain", false);
  expect(screen.queryByRole("status")).toBeNull();
});

it("goes away with Esc, and at another step", async () => {
  const { rerender } = render(<Page />);
  await userEvent.click(screen.getByRole("button", { name: "Ask" }));
  await userEvent.keyboard("{Escape}");
  expect(screen.queryByRole("status")).toBeNull();
  await userEvent.click(screen.getByRole("button", { name: "Ask" }));
  // There's nothing in that one that Dogear can do.
  rerender(<Page at={step("Look around")} />);
  expect(screen.queryByRole("status")).toBeNull();
  expect(screen.queryByRole("button", { name: "Ask" })).toBeNull();
});

it("waits for the app to be open", async () => {
  render(<Page running={[]} />);
  await userEvent.click(screen.getByRole("button", { name: "Ask" }));
  expect(screen.getByRole("status").textContent).toContain("Open Lantern first.");
  expect(screen.getByRole("button", { name: /Start/ }).hasAttribute("disabled")).toBe(true);
  await userEvent.keyboard("{Enter}");
  expect(api.startTestRun).not.toHaveBeenCalled();
});

it("shows that it's on, and can be stopped", async () => {
  render(<Page run={testRun([], { on: "Rain", of: ["Rain"], part: true, ended: "" })} />);
  expect(screen.getByRole("status").textContent).toBe("Leave Lantern in front, and don't touch it.");
  expect(screen.queryByRole("button", { name: "Ask" })).toBeNull();
  await userEvent.click(screen.getByRole("button", { name: "Stop it" }));
  expect(api.stopTestRun).toHaveBeenCalledOnce();
});

it("asks first if the step changes something, and No starts nothing", async () => {
  const sure = step("Rain", { sure: "This floods the square. Is that fine?", commands: ["weather rain"] });
  render(<Page at={sure} />);
  await userEvent.click(screen.getByRole("button", { name: "Ask" }));
  await userEvent.keyboard("{Enter}");
  expect(screen.getByText("This floods the square. Is that fine?")).toBeTruthy();
  await userEvent.keyboard("{Enter}n");
  expect(screen.queryByText("This floods the square. Is that fine?")).toBeNull();
  expect(api.startTestRun).not.toHaveBeenCalled();
  await userEvent.keyboard("{Enter}y");
  expect(api.startTestRun).toHaveBeenCalledExactlyOnceWith(expect.anything(), ["story keep", "This floods the square. Is that fine?", "weather rain", "story back"], "Rain", false);
});

it("says that your story is coming back, and can't be stopped then", () => {
  render(<Page run={testRun([], { on: "Rain", of: ["Rain"], part: true, ended: "", back: true })} />);
  expect(screen.getByRole("status").textContent).toBe("The step is over. Leave Lantern open until your story is back.");
  expect(screen.getByRole("button", { name: "Stop it" }).hasAttribute("disabled")).toBe(true);
});

it("asks first if the app can't keep your story safe", async () => {
  render(<Page running={[{ ...LANTERN, runsCommands: ["weather"] }]} />);
  await userEvent.click(screen.getByRole("button", { name: "Ask" }));
  await userEvent.keyboard("{Enter}");
  expect(screen.getByText(/This version can't keep your story safe/)).toBeTruthy();
  expect(api.startTestRun).not.toHaveBeenCalled();
});
