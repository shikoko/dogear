import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Running } from "./api";
import type { After, Plan } from "./planApi";
import { StepBox } from "./StepBox";
import { StepWords } from "./StepWords";
import { NO_NEEDS, part, plan, step } from "./testPlan";

const api = vi.hoisted(() => ({ runInApp: vi.fn(), takeMeThere: vi.fn(), takeMeTo: vi.fn() }));
vi.mock("./api", () => api);
const plans = vi.hoisted(() => ({ backToApp: vi.fn(), answerStep: vi.fn(), goToStep: vi.fn(), writeOnStep: vi.fn(), takePicture: vi.fn(), deletePicture: vi.fn() }));
vi.mock("./planApi", () => plans);
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset:${path}` }));

const picture = () => part("picture", "");
const asks = step("Compare the frame rate", {
  parts: [part("do", "make it rain", ["weather rain"]), picture(), part("do", "stop the rain", ["weather clear"]), picture()],
});
const asksNothing = step("Compare the frame rate", { parts: asks.parts.filter((it) => it.what === "do") });
const lantern: Running = { project: "Lantern", version: "", runsCommands: ["weather"] };
const nothing = () => {};

/** The plan as the app has it, once it's read again. */
let kept: Plan;

beforeEach(() => {
  localStorage.clear();
  for (const command of [...Object.values(api), ...Object.values(plans)]) command.mockReset().mockResolvedValue(undefined);
  plans.takePicture.mockImplementation(async (_: Plan, key: string, { number, did, words }: After) => {
    const before = kept.pictures[key] ?? [];
    const name = `${before.length + 1}`;
    kept = { ...kept, pictures: { [key]: [...before, { name, file: `${name}.png`, small: `${name}.jpg`, after: number, did, words }] } };
  });
  Element.prototype.scrollIntoView = vi.fn();
});
afterEach(cleanup);

function Box() {
  const [now, setNow] = useState(kept);
  const about = { checks: null, version: "", shortcut: "Alt+A", draft: undefined, fresh: false };
  return <StepBox plan={now} running={[lantern]} {...about} onDraft={nothing} onChanged={async () => setNow(kept)} onClose={nothing} />;
}
function Page({ keys = true }: { keys?: boolean }) {
  const [now, setNow] = useState(kept);
  const about = { notes: [], made: [], checks: undefined, runs: null, needs: NO_NEEDS, keys };
  const [failed, setFailed] = useState("");
  const change = (asked: Promise<void>) => asked.then(() => (setNow(kept), true)).catch((why: unknown) => (setFailed(String(why)), false));
  return (
    <>
      <StepWords plan={now} step={now.sections[0]!.steps[0]!} running={[lantern]} {...about} change={change} onRun={nothing} onNote={nothing} onStep={nothing} />
      {failed && <p role="alert">{failed}</p>}
    </>
  );
}
const showing = (on = asks, rest: Partial<Plan> = {}) => (kept = plan({ on: on.key, sections: [{ name: "", about: "", steps: [on] }], ...rest }));
const user = userEvent.setup();
/** What each picture was taken after. */
const afters = () => plans.takePicture.mock.calls.map(([, , after]) => (after as After).number);
const took = (count: number) => waitFor(() => expect(document.querySelectorAll(".small-shot, figure")).toHaveLength(count));

describe("P in the small box", () => {
  it("adds a picture beside what you did last, and before that in a line of its own", async () => {
    showing(asksNothing);
    render(<Box />);
    await user.keyboard("p");
    await took(1);
    expect(document.querySelectorAll(".shot-row .small-shot")).toHaveLength(1);
    await user.keyboard("1p");
    await took(2);
    await user.keyboard("p");
    await took(3);
    await user.keyboard("2p");
    await took(4);
    expect(afters()).toEqual([0, 1, 1, 2]);
    expect(plans.takePicture).toHaveBeenLastCalledWith(expect.objectContaining({ name: kept.name }), asksNothing.key, { number: 2, did: "weather clear", words: "Stop the rain" });
    const line = screen.getByText("Make it rain").closest(".part");
    expect([...(line?.querySelectorAll("img") ?? [])].map((it) => it.getAttribute("src"))).toEqual(["asset:2.jpg", "asset:3.jpg"]);
  });

  it("takes the ones that the plan asks for, which have a number too", async () => {
    showing();
    render(<Box />);
    expect(screen.getAllByRole("button", { name: /Take picture/ }).map((it) => it.textContent)).toEqual(["2 Take picture", "4 Take picture"]);
    // The command is done before the picture, however quickly you press.
    let ran = nothing;
    api.runInApp.mockReturnValueOnce(new Promise<void>((done) => (ran = done)));
    await user.keyboard("1p");
    expect(plans.takePicture).not.toHaveBeenCalled();
    ran();
    await took(1);
    expect(screen.getByRole("button", { name: "2 Take picture again" }).className).toContain("is-worked");
    await user.keyboard("4");
    await took(2);
    await user.keyboard("p");
    await took(3);
    expect(afters()).toEqual([2, 4, 4]);
  });

  it("shows that it's taking one, and says why it couldn't", async () => {
    showing();
    let fails = nothing;
    plans.takePicture.mockReturnValueOnce(new Promise((_, no) => (fails = () => no("Recording is paused"))));
    render(<Box />);
    await user.keyboard("2");
    const key = document.querySelector("footer .switch[aria-busy='true']");
    expect(key?.textContent).toContain("Picture");
    await user.keyboard("p4");
    fails();
    expect(await screen.findByRole("alert")).toHaveProperty("textContent", "Recording is paused");
    expect(document.querySelector("[aria-busy='true']")).toBeNull();
    expect(afters()).toEqual([2]);
    expect(screen.getAllByRole("button", { name: "2 Take picture" })).toHaveLength(1);
  });
});

describe("the pictures of a step in the notebook", () => {
  it("are taken from their lines or with P, and are side by side with what they're of", async () => {
    showing();
    render(<Page />);
    const kbds = () => [...document.querySelectorAll(".places kbd")].map((it) => it.closest("li")?.querySelector("p")?.textContent);
    expect([kbds(), screen.queryByText("Your picture")]).toEqual([[], null]);
    await user.click(screen.getByRole("button", { name: "Run weather rain in the app" }));
    await waitFor(() => expect(kbds()).toEqual(["Make it rain"]));
    await user.keyboard("p");
    await took(1);
    expect(screen.getByText("Your picture")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Take picture" }));
    await took(2);
    expect(screen.getByText("Your pictures")).toBeTruthy();
    expect([...document.querySelectorAll("figcaption")].map((it) => it.textContent)).toEqual(["Make it rain", "Stop the rain"]);
    expect(afters()).toEqual([2, 4]);
  });

  it("can be looked at closely, and deleted then", async () => {
    showing();
    kept.pictures = { [asks.key]: [{ name: "1.png", file: "1.png", small: "1.jpg", after: 1, did: "weather rain" }] };
    render(<Page />);
    expect(screen.getByRole("img", { name: "weather rain" }).getAttribute("src")).toBe("asset:1.jpg");
    expect(screen.queryByRole("button", { name: "Move to the Recycle Bin" })).toBeNull();
    await user.click(screen.getByTitle("Show it large"));
    expect(screen.getByRole("img", { name: "weather rain" }).getAttribute("src")).toBe("asset:1.png");
    await user.click(screen.getByRole("button", { name: "Move to the Recycle Bin" }));
    expect(plans.deletePicture).toHaveBeenCalledWith(kept, "1.png");
  });

  it("aren't yours to change while somebody else has the plan", async () => {
    const held = { number: 2, name: "Ana", mine: false, since: 0, last: 0, lost: false };
    showing(asks, { shared: true, held });
    kept.pictures = { [asks.key]: [{ name: "1.png", file: "1.png", small: "1.jpg", after: 0 }] };
    render(<Page />);
    await user.keyboard("p");
    await user.click(screen.getByTitle("Show it large"));
    expect(screen.queryByRole("button", { name: "Move to the Recycle Bin" })).toBeNull();
    expect(plans.takePicture).not.toHaveBeenCalled();
  });
});
