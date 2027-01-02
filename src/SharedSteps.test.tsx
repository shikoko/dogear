// A step that checks several notes: it's there once, with all of them, and any one of them can be still wrong.
import { cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Listed } from "./api";
import { eachOf } from "./lib/shared";
import type { Answer, Plan, Step } from "./planApi";
import { PlanPage } from "./PlanPage";
import { StepBox } from "./StepBox";
import { noteSteps, plan, sentAnswers, step } from "./testPlan";
import { allSteps } from "./testWays";

const api = vi.hoisted(() => ({ answerStep: vi.fn(), wrongAtStep: vi.fn(), goToStep: vi.fn(), writeOnStep: vi.fn(), planResults: vi.fn(), toldResults: vi.fn() }));
vi.mock("./planApi", () => api);
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset:${path}` }));

const note = (id: string, text: string, fix: string): Listed => ({
  project: "Lantern",
  id,
  folder: `C:\\Dogear\\Lantern\\${id}`,
  unreadable: "",
  note: { text, status: "check", fix, app: "a.exe", window: "", at: "", picture: "picture.png", clip: "", frames: [], clipSeconds: 0, problem: "" },
});
const NOTES = [
  note("bench", "The bench blocks the door", "Moved the bench"),
  note("lamp", "The lamp shines through the wall", "Added a shadow"),
  note("door", "The door squeaks", "Oiled it"),
];
const WALK = "Walk to the bakery";
const at = (id: string) => `${WALK} [${id}]`;

let now: Plan;
let show: () => void;

/** Answers as the app does: the next is the next note of the step, then one before it, then the next step. */
function answer(keys: string[], given: Answer | null, goOn: boolean) {
  const answers = { ...now.answers };
  for (const key of keys) {
    if (given) answers[key] = given;
    else delete answers[key];
  }
  const open = eachOf(now).filter((it) => !answers[it.key]);
  const after = open.find((it) => it.text === WALK) ?? open[0];
  now = { ...now, answers, on: goOn ? (after?.key ?? "") : now.on };
}

beforeEach(() => {
  for (const command of Object.values(api)) command.mockReset().mockResolvedValue(undefined);
  api.answerStep.mockImplementation(async (_: Plan, steps: Step[], given: Answer | null, goOn: boolean) => answer(steps.map((it) => it.key), given, goOn));
  api.wrongAtStep.mockImplementation(async (_: Plan, key: string, text: string) => answer([key], { verdict: "wrong", text }, true));
  api.goToStep.mockImplementation(async (_: Plan, key: string) => void (now = { ...now, on: key }));
  Element.prototype.scrollIntoView = vi.fn();
});
afterEach(cleanup);

const steps = () => noteSteps(WALK, ["bench", "lamp", "door"]);
const start = (rest: Partial<Plan>) =>
  (now = plan({ on: at("bench"), sections: [{ name: "", about: "", steps: [...steps(), step("Look around")] }], ...rest }));

function openPage(rest: Partial<Plan> = {}, notes = NOTES) {
  start(rest);
  const change = async (asked: Promise<void>) => {
    await asked;
    show();
    return true;
  };
  const page = () => <PlanPage plan={now} others={[]} notes={notes} running={[]} change={change} onNext={vi.fn()} onPlan={vi.fn()} onNote={vi.fn()} />;
  const { rerender } = render(page());
  show = () => rerender(page());
  return userEvent.setup();
}

function openBox(rest: Partial<Plan> = {}) {
  start(rest);
  const onChanged = async () => show();
  const box = () => (
    <StepBox
      plan={now}
      checks={NOTES.find((it) => at(it.id) === now.on) ?? null}
      notes={NOTES}
      version=""
      shortcut=""
      running={[]}
      draft=""
      onDraft={vi.fn()}
      fresh
      onChanged={onChanged}
      onClose={vi.fn()}
    />
  );
  const { rerender } = render(box());
  show = () => rerender(box());
  return userEvent.setup();
}

const button = (name: string | RegExp) => screen.getByRole("button", { name });
const sent = () => sentAnswers(api.answerStep.mock.calls);
/** Its notes, with where each stands and what's under it. */
const its = () => [...document.querySelectorAll(".its-note")].map((it) => [it.querySelector("[role=img]")?.getAttribute("aria-label"), it.querySelector(".words")?.textContent]);
const isAt = (words: string) => waitFor(() => expect(document.querySelector(".its-note[aria-current=true] b")?.textContent).toBe(words));

describe("in the notebook", () => {
  it("is one step, and one press says that all of its notes are fixed", async () => {
    const user = openPage();
    await allSteps(user);
    expect(document.querySelectorAll(".row")).toHaveLength(2);
    expect(within(button(WALK)).getByText("3 notes")).toBeTruthy();
    await user.keyboard("{Escape}");
    expect(screen.getByRole("heading", { name: /^Are your 3 notes fixed\?/ })).toBeTruthy();
    expect(its().map(([, words]) => words)).toEqual(NOTES.map((it) => it.note.text));
    await user.click(button("All fixed"));
    expect(sent()).toEqual([[["bench", "lamp", "door"].map(at), { verdict: "done" }, true]]);
    await waitFor(() => expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Look around"));
    await allSteps(user);
    expect(button(`Done: ${WALK}`)).toBeTruthy();
  });

  it("takes one note that's still wrong, and the rest at once", async () => {
    const user = openPage();
    await user.keyboard("{ArrowDown}");
    await isAt("The lamp shines through the wall");
    expect(screen.getByText("Added a shadow")).toBeTruthy();
    await user.keyboard("w");
    await user.type(screen.getByLabelText("What's still wrong with this one?"), "It's still bright{Enter}");
    expect(api.wrongAtStep).toHaveBeenCalledWith(expect.anything(), at("lamp"), "It's still bright");
    await isAt("The bench blocks the door");
    expect(its()[1]).toEqual(["Still wrong", "The lamp shines through the wallIt's still bright"]);
    // The step is still open, because two of its notes are.
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(WALK);
    await user.click(button("The rest is fixed"));
    expect(sent()).toEqual([[[at("bench"), at("door")], { verdict: "done" }, true]]);
    await waitFor(() => expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Look around"));
    await allSteps(user);
    expect(button(`Wrong: ${WALK}`)).toBeTruthy();
  });

  it("takes back what's wrong with one, or the tick of the others", async () => {
    const answers = { [at("bench")]: { verdict: "done" }, [at("lamp")]: { verdict: "wrong", text: "Bright" }, [at("door")]: { verdict: "done" } } as const;
    const user = openPage({ on: at("lamp"), answers });
    await user.click(button("Undo"));
    expect(sent().at(-1)).toEqual([[at("lamp")], null, false]);
    await user.click(button(/^Fixed The bench blocks the door/));
    await isAt("The bench blocks the door");
    await user.click(button("Undo"));
    expect(sent().at(-1)).toEqual([[at("bench"), at("door")], null, false]);
  });

  it("is ticked in the list for all of its notes", async () => {
    const user = openPage({ on: "Look around" });
    await allSteps(user);
    await user.click(button(`Tick: ${WALK}`));
    expect(sent()).toEqual([[["bench", "lamp", "door"].map(at), { verdict: "done" }, false]]);
    await user.click(button(`Tick: ${WALK}`));
    expect(sent().at(-1)).toEqual([["bench", "lamp", "door"].map(at), null, false]);
  });

  it("opens at the note that has to be tested again", async () => {
    const answers = { [at("bench")]: { verdict: "done" }, [at("door")]: { verdict: "done" } } as const;
    const user = openPage({ on: "Look around", answers, before: { [at("lamp")]: { verdict: "wrong" } } });
    await allSteps(user);
    await user.click(button(`Test again: ${WALK}`));
    await isAt("The lamp shines through the wall");
    expect(its().map(([state]) => state)).toEqual(["Fixed", "Test again", "Fixed"]);
    expect(button("Fixed")).toBeTruthy();
  });

  it("says that a note is deleted, and still has the others", async () => {
    const old = "2026-11-20 184210 too-dark-here";
    const user = openPage({ on: at(old), sections: [{ name: "", about: "", steps: noteSteps(WALK, [old, "lamp"]) }] });
    expect(its().map(([, words]) => words)).toEqual(["Too dark here", "The lamp shines through the wall"]);
    expect(screen.getByText("This note is deleted.")).toBeTruthy();
    await user.keyboard("{ArrowDown}");
    expect(await screen.findByText("Added a shadow")).toBeTruthy();
  });
});

describe("in the small box", () => {
  it("shows all of its notes with their fixes, and Enter is for all of them", async () => {
    const user = openBox();
    expect(screen.getByText("Step 1 of 2")).toBeTruthy();
    expect(screen.getByText("3 notes")).toBeTruthy();
    expect(its()).toEqual(NOTES.map((it) => ["Open", it.note.text + it.note.fix]));
    expect(screen.getByText("All fixed")).toBeTruthy();
    await user.keyboard("{Enter}");
    expect(sent()).toEqual([[["bench", "lamp", "door"].map(at), { verdict: "done" }, true]]);
    expect(await screen.findByText("Look around")).toBeTruthy();
  });

  it("goes to the one that's still wrong with the arrows, and to other steps past its notes", async () => {
    const user = openBox();
    await user.keyboard("{ArrowDown}{ArrowDown}{ArrowUp}");
    expect(api.goToStep.mock.calls.map(([, key]) => key as string)).toEqual([at("lamp"), at("door"), at("lamp")]);
    await isAt("The lamp shines through the wall");
    await user.click(button(/This one isn't$/));
    // The note is about where you are.
    expect(api.writeOnStep).toHaveBeenCalled();
    await user.keyboard("{ArrowRight}");
    expect(api.goToStep).toHaveBeenLastCalledWith(expect.anything(), "Look around");
    await screen.findByText("Look around");
    await user.keyboard("{ArrowLeft}");
    expect(api.goToStep).toHaveBeenLastCalledWith(expect.anything(), at("bench"));
  });
});
