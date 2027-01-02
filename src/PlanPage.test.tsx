import { act, cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Listed, Running } from "./api";
import { stepsOf } from "./lib/plans";
import type { Answer, Plan, Step } from "./planApi";
import { PlanPage } from "./PlanPage";
import { menu, part, plan, sentAnswers, step } from "./testPlan";
import { allSteps, goBack, more } from "./testWays";

const api = vi.hoisted(() => ({
  answerStep: vi.fn(),
  wrongAtStep: vi.fn(),
  wrongAsNoted: vi.fn(),
  goToStep: vi.fn(),
  planResults: vi.fn(),
  toldResults: vi.fn(),
  deletePlan: vi.fn(),
}));
vi.mock("./planApi", () => api);
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset:${path}` }));

const BENCH: Listed = {
  project: "Lantern",
  id: "bench",
  folder: "C:\\Dogear\\Lantern\\bench",
  unreadable: "",
  note: {
    text: "The bench blocks the door",
    status: "check",
    fix: "Moved the bench",
    app: "a.exe",
    window: "",
    at: "",
    picture: "picture.png",
    clip: "",
    frames: [],
    clipSeconds: 0,
    problem: "",
  },
};

const LAMP: Listed = { ...BENCH, id: "lamp", note: { ...BENCH.note, text: "The lamp shines through the wall", fix: "Added a shadow" } };

let now: Plan;
let notes: Listed[];
let show: () => void;
const onPlan = vi.fn();
const onNote = vi.fn();
const change = async (asked: Promise<void>) => {
  await asked;
  show();
  return true;
};
const writeText = vi.fn<(text: string) => Promise<void>>();

/** Answers as the app does: the next step is the next one without an answer. */
function answer(key: string, given: Answer | null, goOn: boolean) {
  const answers = { ...now.answers };
  if (given) answers[key] = given;
  else delete answers[key];
  const steps = stepsOf(now);
  const open = steps.filter((it) => !answers[it.key]);
  const after = open.find((it) => steps.indexOf(it) > steps.findIndex((other) => other.key === key)) ?? open[0];
  now = { ...now, answers, on: goOn ? (after?.key ?? "") : now.on };
}

beforeEach(() => {
  notes = [BENCH, LAMP];
  for (const command of [...Object.values(api), onPlan, onNote]) command.mockReset().mockResolvedValue(undefined);
  api.answerStep.mockImplementation(async (_: Plan, [step]: [Step], given: Answer | null, goOn: boolean) => answer(step.key, given, goOn));
  api.wrongAtStep.mockImplementation(async (_: Plan, key: string, text: string) => answer(key, { verdict: "wrong", text }, true));
  api.goToStep.mockImplementation(async (_: Plan, key: string) => void (now = { ...now, on: key }));
  api.planResults.mockResolvedValue({ text: "How it went", notes: [] });
  Element.prototype.scrollIntoView = vi.fn(async () => {});
  writeText.mockReset().mockResolvedValue(undefined);
});
afterEach(cleanup);

/** The agent gives every step an id. */
const withIds = (it: Plan): Plan => ({
  ...it,
  on: `id ${it.on}`,
  sections: it.sections.map((section) => ({
    ...section,
    steps: section.steps.map((one) => ({ ...one, key: `id ${one.key}`, was: [one.key] })),
  })),
});

function open(rest: Partial<Plan> = {}, others: Plan[] = [], running: Running[] = []) {
  now = plan(rest);
  const user = userEvent.setup();
  Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
  const page = () => <PlanPage plan={now} others={others} notes={notes} running={running} change={change} onNext={vi.fn()} onPlan={onPlan} onNote={onNote} />;
  const { rerender } = render(page());
  show = () => rerender(page());
  return user;
}
const title = () => screen.getByRole("heading", { level: 1 }).textContent;
const button = (name: string | RegExp) => screen.getByRole("button", { name });
const tile = (name: string) => screen.getByRole("heading", { name }).parentElement?.querySelector(".number")?.getAttribute("aria-label");
const reaches = (words: string) => waitFor(() => expect(title()).toBe(words));

describe("a test plan", () => {
  it("goes from step to step with Enter, and stops where Claude has to answer first", async () => {
    const user = open();
    expect(title()).toBe("Build it");
    await user.keyboard("{Enter}");
    await reaches("Tell Claude");
    // Here Enter copies, so that holding it down can't go past the stop.
    await user.keyboard("{Enter}");
    await waitFor(() => expect(writeText).toHaveBeenCalledWith("How it went"));
    expect(title()).toBe("Tell Claude");
    await user.keyboard("g");
    await reaches("Walk in the rain");
  });

  it("asks what's wrong, and saves it for that step", async () => {
    const user = open({ on: "Walk in the rain" });
    await user.keyboard("w");
    await user.type(screen.getByLabelText("What's wrong?"), "It snows{Enter}");
    expect(api.wrongAtStep).toHaveBeenCalledWith(expect.anything(), "Walk in the rain", "It snows");
    await reaches("The bench");
    expect(screen.queryByLabelText("What's wrong?")).toBeNull();
  });

  it("doesn't ask why if you made notes there, and then asks what else is wrong", async () => {
    const made = (id: string, text: string): Listed => ({ ...BENCH, id, note: { ...BENCH.note, text, status: "new", fix: "", plan: "rain", step: "Walk in the rain" } });
    const user = open({ on: "Walk in the rain", noted: { "Walk in the rain": ["dry", "snow"] } });
    notes = [made("snow", "It snows"), made("dry", "It's dry"), BENCH];
    show();
    api.wrongAsNoted.mockImplementation(async (_: Plan, key: string) => answer(key, { verdict: "wrong", text: "It's dry\nIt snows" }, true));
    await user.click(button("Wrong"));
    expect(api.wrongAsNoted).toHaveBeenCalledWith(expect.anything(), "Walk in the rain");
    await reaches("The bench");
    await user.keyboard("{ArrowLeft}");
    await reaches("Walk in the rain");
    await user.keyboard("w");
    expect(screen.getByLabelText<HTMLTextAreaElement>("What else is wrong?").value).toBe("");
  });

  it("leaves what you're typing alone when the agent gives the step an id", async () => {
    const user = open({ on: "Walk in the rain" });
    await user.keyboard("w");
    await user.type(screen.getByLabelText("What's wrong?"), "It sn");
    now = withIds(now);
    act(() => show());
    await user.type(screen.getByLabelText("What's wrong?"), "ows{Enter}");
    expect(api.wrongAtStep).toHaveBeenCalledWith(expect.anything(), "id Walk in the rain", "It snows");
  });

  it("keeps an answer you typed when the agent gives the step an id", async () => {
    const user = open({ on: "Is it too dark?" });
    await user.type(screen.getByLabelText("Your answer"), "A bit");
    now = withIds(now);
    act(() => show());
    expect(document.activeElement).toBe(screen.getByLabelText("Your answer"));
    await user.keyboard(" more{Enter}");
    expect(sentAnswers(api.answerStep.mock.calls)).toContainEqual([["id Is it too dark?"], { verdict: "done", text: "A bit more" }, true]);
  });

  it("shows the fix that a step checks, and asks if it's fixed", async () => {
    const user = open({ on: "The bench" });
    expect(screen.getByText("Moved the bench")).toBeTruthy();
    await user.click(button("Fixed"));
    expect(sentAnswers(api.answerStep.mock.calls)).toContainEqual([["The bench"], { verdict: "done" }, true]);
  });

  it("shows the menu, the wait and what you should see on their own", async () => {
    const words = "Run Tools > Rain > Try It. After some minutes it rains";
    const long = step(words, {
      title: "Run Try It",
      parts: [menu("Tools", "Rain", "Try It"), part("wait", "some minutes"), part("see", "it rains"), part("see", "`stat wet` says 1")],
    });
    const user = open({ on: words, sections: [{ name: "Rain", about: "Before the shops open.", steps: [long] }] });
    expect(title()).toBe("Run Try It");
    expect(screen.getAllByRole("listitem").filter((it) => it.title).map((it) => it.title)).toEqual(["Tools", "Rain", "Try It"]);
    for (const name of ["In the menu", "Wait", "You should see", "About this part"]) {
      expect(screen.getByRole("heading", { name })).toBeTruthy();
    }
    expect(screen.getByText("Some minutes")).toBeTruthy();
    expect(screen.getByText("It rains")).toBeTruthy();
    expect(screen.getByText("stat wet").tagName).toBe("CODE");
    await allSteps(user);
    expect(button("Run Try It").title).toBe(words);
  });

  it("shows each thing to do with its command, in order", async () => {
    const well = step("Draw water", {
      parts: [part("do", "go to the well", ["go well"]), part("see", "the cat"), part("do", "lower the bucket"), part("do", "", ["moon full"])],
    });
    const user = open({ on: "Draw water", sections: [{ name: "", about: "", steps: [well] }] });
    const lines = [...document.querySelectorAll(".step-parts > li")].map((it) => it.textContent);
    expect(lines).toEqual(["Go to the wellgo well", "You should seeThe cat", "Lower the bucket", "Commandmoon full"]);
    await user.click(button("Copy moon full"));
    expect(writeText).toHaveBeenCalledWith("moon full");
  });

  it("keeps commands together if nothing says what each is for", () => {
    const well = step("Go. It shines", { title: "Go", commands: ["go well", "moon full"], parts: [part("see", "It shines")] });
    open({ on: "Go. It shines", sections: [{ name: "", about: "", steps: [well] }] });
    expect(screen.getByRole("heading", { name: "Commands" }).parentElement?.querySelectorAll(".command")).toHaveLength(2);
    expect(document.querySelectorAll(".command")).toHaveLength(2);
  });

  it("shows a note without a fix, and opens it", async () => {
    const steps = [step("Look", { note: "gone" }), step("The dog", { note: "bench" })];
    const fix = BENCH.note.fix;
    BENCH.note.fix = "";
    const user = open({ on: "The dog", sections: [{ name: "", about: "", steps }] });
    BENCH.note.fix = fix;
    expect(screen.getByRole("heading", { name: "Your note" })).toBeTruthy();
    await user.click(button("The bench blocks the door"));
    expect(onNote).toHaveBeenCalledWith(BENCH);
    expect(button("Done")).toBeTruthy();
  });

  it("takes an answer back, and stays on the step", async () => {
    const user = open({ answers: { "Build it": { verdict: "done" } } });
    await user.click(button("Undo"));
    expect(sentAnswers(api.answerStep.mock.calls)).toContainEqual([["Build it"], null, false]);
    expect(title()).toBe("Build it");
    expect(screen.queryByRole("button", { name: "Undo" })).toBeNull();
  });

  it("ticks another step on the page with them all, and goes back to this one", async () => {
    const user = open();
    await allSteps(user);
    // Enter would tick the step you can't see.
    await user.keyboard("{Enter}");
    expect(api.answerStep).not.toHaveBeenCalled();
    await user.click(button("Tick: Walk in the rain"));
    expect(sentAnswers(api.answerStep.mock.calls)).toContainEqual([["Walk in the rain"], { verdict: "done" }, false]);
    expect(title()).toBe("All steps");
    await goBack(user);
    expect(title()).toBe("Build it");
  });

  it("keeps an answer you're typing while you look at another step", async () => {
    const user = open({ on: "Is it too dark?" });
    await user.type(screen.getByLabelText("Your answer"), "A bit");
    await allSteps(user);
    await user.click(button("The bench"));
    await reaches("The bench");
    await allSteps(user);
    await user.click(button("Question: Is it too dark?"));
    expect(screen.getByLabelText<HTMLTextAreaElement>("Your answer").value).toBe("A bit");
    await user.keyboard("{Enter}");
    expect(sentAnswers(api.answerStep.mock.calls)).toContainEqual([["Is it too dark?"], { verdict: "done", text: "A bit" }, true]);
  });

  it("shows what you said last time, and in which version", () => {
    open({ before: { "Build it": { verdict: "wrong", text: "It stopped", version: "0.4.11" } } });
    expect(screen.getByText("Test again")).toBeTruthy();
    expect(screen.getByRole("heading", { name: "What you said last time, in 0.4.11" })).toBeTruthy();
    expect(screen.getByText("It stopped")).toBeTruthy();
  });

  it("says when you're running another version than the plan is for", () => {
    for (const version of ["0.4.9", "0.4.13"]) {
      open({}, [], [{ project: "Lantern", version }]);
      expect(screen.getByText(`This plan is for 0.4.12, and you're running ${version}.`)).toBeTruthy();
      cleanup();
    }
    open({}, [], [{ project: "Lantern", version: "0.4.12" }]);
    expect(screen.queryByText(/This plan is for/)).toBeNull();
  });

  it("ends on how it went, and can go back to the last step", async () => {
    const answers = Object.fromEntries(stepsOf(plan()).map((it) => [it.key, { verdict: "done" as const }]));
    const user = open({ on: "", answers: { ...answers, "Is it too dark?": { verdict: "skipped" } } });
    expect(title()).toBe("That's the whole plan");
    expect(tile("Done")).toBe("4");
    expect(tile("Skipped")).toBe("1");
    await user.keyboard("{Enter}");
    await screen.findByText("The results are copied. Paste them to Claude.");
    await user.keyboard("{ArrowLeft}");
    await reaches("Is it too dark?");
  });

  it("follows the small box over the app", async () => {
    open();
    now = { ...now, on: "The bench" };
    show();
    await reaches("The bench");
  });

  it("copies a command", async () => {
    const user = open();
    await user.click(button("Copy npm run game"));
    expect(writeText).toHaveBeenCalledWith("npm run game");
  });

  it("lights up the mark under the pointer, says which step it is, and opens it with a click", async () => {
    const user = open({ answers: { "Build it": { verdict: "done" } }, on: "Tell Claude" });
    const marks = document.querySelectorAll(".lights u");
    const card = () => document.querySelector(".light-card")?.textContent;
    expect(marks).toHaveLength(5);
    await user.hover(marks[0]);
    expect(marks[0].className).toBe("is-done lit");
    expect(card()).toBe("Step 1 of 5DoneBuild it");
    await user.hover(marks[1]);
    expect(card()).toBe("Step 2 of 5You're hereTell Claude");
    expect(document.querySelectorAll(".lights .lit")).toHaveLength(1);
    await user.click(marks[3]);
    await reaches("The bench");
    await user.unhover(marks[3]);
    expect(card()).toBeUndefined();
  });

  it("presses the button you reached with Tab, instead of ticking the step", async () => {
    const user = open();
    button("Done").focus();
    await user.tab();
    expect(document.activeElement).toBe(button("Wrong"));
    await user.keyboard("{Enter}");
    expect(screen.getByLabelText("What's wrong?")).toBeTruthy();
    expect(api.answerStep).not.toHaveBeenCalled();
  });

  it("has its title at the top, and its branch over its steps", async () => {
    const user = open({ title: "The sea at `night`", part: { number: 3, of: null } });
    expect(screen.getByRole("banner").querySelector("b")?.textContent).toBe("3. The sea at night");
    await allSteps(user);
    expect(document.querySelector(".facts code")?.textContent).toBe("feature/rain");
    expect(button("Copy the branch's name")).toBeTruthy();
  });

  it("says where it is in its round, and goes to the whole round", async () => {
    const [sea, rain] = [3, 4].map((number) => plan({ name: `${number}`, title: "The sea at night", round: "The big build", part: { number, of: null } }));
    const onRound = vi.fn();
    const round = { key: "big", name: "The big build", plans: [rain!, sea!] };
    render(<PlanPage plan={sea!} others={[]} round={round} onRound={onRound} notes={[]} running={[]} change={change} onNext={vi.fn()} onPlan={onPlan} onNote={onNote} />);
    const name = screen.getByRole("banner").querySelector("b");
    expect([name?.textContent, name?.title]).toEqual(["The sea at night", "The sea at night\n2 of 2 in The big build"]);
    await more(userEvent, "See the whole round");
    expect(onRound).toHaveBeenCalledWith(round);
  });

  it("is called after its branch without a title", () => {
    open({ title: "" });
    expect(within(screen.getByRole("banner")).getAllByText("feature/rain").map((it) => it.tagName)).toEqual(["B"]);
  });

  it("is moved to the Recycle Bin from the button with the dots", async () => {
    const user = open();
    expect(screen.queryByRole("button", { name: /Recycle Bin/ })).toBeNull();
    await more(user, "Move to the Recycle Bin");
    expect(api.deletePlan).toHaveBeenCalled();
    // The menu is closed again.
    expect(screen.queryByRole("button", { name: /Recycle Bin/ })).toBeNull();
  });

  it("says in its menu that the results are copied", async () => {
    const user = open();
    await more(user, "Copy results so far");
    expect(await screen.findByRole("button", { name: "Copied. Paste it to Claude" })).toBeTruthy();
    expect(writeText).toHaveBeenCalledWith("How it went");
  });

  it("says why a plan can't be read, and offers nothing to answer", () => {
    open({ unreadable: "It isn't text.", sections: [], on: "" });
    expect(screen.getByRole("alert").textContent).toBe("It isn't text.");
    expect(screen.queryByRole("button", { name: /^Copy the results/ })).toBeNull();
  });
});
