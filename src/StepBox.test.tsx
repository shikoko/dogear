import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Listed, NoteView } from "./api";
import { NoteBox } from "./NoteBox";
import type { Plan } from "./planApi";
import { menu, part, plan, sentAnswers, step } from "./testPlan";
import { NO_WIKI } from "./testWiki";

const notes = vi.hoisted(() => ({ noteBox: vi.fn(), discardNote: vi.fn(), fitNote: vi.fn(), saveNote: vi.fn(), onNoteBox: vi.fn(), takeMeThere: vi.fn() }));
vi.mock("./api", () => notes);
const api = vi.hoisted(() => ({
  answerStep: vi.fn(),
  goToStep: vi.fn(),
  writeOnStep: vi.fn(),
  wrongAsNoted: vi.fn(),
  backToStep: vi.fn(),
  backToApp: vi.fn(),
  planResults: vi.fn(),
  toldResults: vi.fn(),
}));
vi.mock("./planApi", () => api);
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset:${path}` }));

let view: NoteView;
const writeText = vi.fn<(text: string) => Promise<void>>();

beforeEach(() => {
  for (const command of [...Object.values(notes), ...Object.values(api)]) command.mockReset().mockResolvedValue(undefined);
  notes.noteBox.mockImplementation(async () => view);
  notes.onNoteBox.mockResolvedValue(() => {});
  Element.prototype.scrollIntoView = vi.fn();
  api.planResults.mockResolvedValue({ text: "How it went", notes: [] });
  writeText.mockReset().mockResolvedValue(undefined);
});
afterEach(cleanup);

async function open(rest: Partial<Plan> = {}, box: Partial<NoteView> = {}) {
  view = {
    number: 1,
    exe: "lantern.exe",
    window: "Lantern",
    project: "Lantern",
    projects: [],
    video: false,
    shortcut: "Alt+Q",
    again: true,
    picture: "",
    pictureSize: null,
    strip: [],
    seconds: 10,
    problem: "",
    step: "",
    aside: false,
    wrong: false,
    back: false,
  talk: false,
    version: "",
    planShortcut: "Alt+A",
    ...NO_WIKI,
    plan: plan(rest),
    checks: null,
    notes: [],
    made: [],
    running: [],
    offline: false,
    free: false,
    ...box,
  };
  const user = userEvent.setup();
  Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
  render(<NoteBox />);
  await screen.findByRole("main");
  return user;
}

describe("the step you're on, over the app", () => {
  it("is done with Enter, and the next one shows", async () => {
    const user = await open();
    expect(screen.getByText("Step 1 of 5")).toBeTruthy();
    api.answerStep.mockImplementation(async () => void (view = { ...view, plan: plan({ on: "Walk in the rain" }) }));
    await user.keyboard("{Enter}");
    expect(sentAnswers(api.answerStep.mock.calls)).toContainEqual([["Build it"], { verdict: "done" }, true]);
    expect(await screen.findByText("Walk in the rain")).toBeTruthy();
  });

  it("copies a command with its number, gives the app the keyboard, and stays open", async () => {
    const user = await open();
    await user.keyboard("1");
    expect(writeText).toHaveBeenCalledWith("npm run game");
    await waitFor(() => expect(api.backToApp).toHaveBeenCalled());
    expect(notes.discardNote).not.toHaveBeenCalled();
  });

  it("stays open and says why, if the command can't be copied", async () => {
    writeText.mockRejectedValue("No clipboard");
    const user = await open();
    await user.keyboard("1");
    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(api.backToApp).not.toHaveBeenCalled();
  });

  it("is wrong without asking why, if you made notes there", async () => {
    const made = ["One is dark", "Two blink"].map((text, at) => ({ project: "Lantern", id: `${at}`, note: { text, status: "new" } }) as Listed);
    const user = await open({}, { made });
    expect(screen.getByText("One is dark") && screen.getByText("Two blink")).toBeTruthy();
    await user.keyboard("w");
    expect(api.wrongAsNoted.mock.calls[0]?.[1]).toBe("Build it");
    expect(api.writeOnStep).not.toHaveBeenCalled();
    // It's wrong already, so there's only more to say.
    view = { ...view, plan: plan({ answers: { "Build it": { verdict: "wrong", text: "One is dark" } } }) };
    await user.keyboard("{ArrowRight}");
    await waitFor(() => expect(notes.noteBox).toHaveBeenCalledTimes(3));
    await user.keyboard("w");
    expect(api.writeOnStep).toHaveBeenCalled();
  });

  it("opens the note box for what's wrong, and Escape comes back from it", async () => {
    const user = await open();
    api.writeOnStep.mockImplementation(async () => void (view = { ...view, plan: null, back: true, step: "Step 1 of 5" }));
    await user.keyboard("w");
    expect(await screen.findByLabelText("What's wrong?")).toBeTruthy();
    expect(screen.getByText("Step 1 of 5")).toBeTruthy();
    await user.keyboard("{Escape}");
    expect(api.backToStep).toHaveBeenCalled();
    expect(notes.discardNote).not.toHaveBeenCalled();
  });

  it("copies the results at a stop, and goes on with G", async () => {
    const user = await open({ on: "Tell Claude" });
    await user.keyboard("{Enter}");
    expect(await screen.findByText("Copied. Paste it to Claude.")).toBeTruthy();
    expect(api.answerStep).not.toHaveBeenCalled();
    await user.keyboard("g");
    expect(sentAnswers(api.answerStep.mock.calls)).toContainEqual([["Tell Claude"], { verdict: "done" }, true]);
  });

  it("takes the answer to a question", async () => {
    const user = await open({ on: "Is it too dark?" });
    await user.keyboard("wet, 1 of 2{Enter}");
    expect(sentAnswers(api.answerStep.mock.calls)).toContainEqual([["Is it too dark?"], { verdict: "done", text: "wet, 1 of 2" }, true]);
  });

  it("goes to other steps with the arrows", async () => {
    const user = await open({ on: "Walk in the rain" });
    await user.keyboard("{ArrowRight}");
    expect(api.goToStep).toHaveBeenCalledWith(expect.anything(), "The bench");
    await user.keyboard("{ArrowLeft}");
    expect(api.goToStep).toHaveBeenLastCalledWith(expect.anything(), "Tell Claude");
  });

  it("shows the menu, the wait, what you should see and your note", async () => {
    const walk = step("Walk", {
      parts: [menu("Tools", "Go To", "Bakery"), part("wait", "a minute"), part("see", "the door opens")],
      note: "bench",
    });
    const note = { text: "The bench blocks the door", status: "check", fix: "Moved the bench", picture: "picture.png" };
    const checks = { project: "Lantern", id: "bench", folder: "C:\\bench", unreadable: "", note } as NoteView["checks"];
    await open({ on: "Walk", sections: [{ name: "", about: "", steps: [walk] }] }, { checks });
    for (const words of ["Bakery", "a minute", "The door opens", "The bench blocks the door", "Moved the bench"]) {
      expect(screen.getByText(words)).toBeTruthy();
    }
    expect(screen.getByText("Still wrong")).toBeTruthy();
    expect(screen.getAllByRole("img")).toHaveLength(1);
  });

  it("has the key of each command beside what it's for", async () => {
    const parts = [part("do", "go to the well", ["go well"]), part("wait", "a minute"), part("do", "look"), part("do", "again", ["moon", "sun"])];
    const user = await open({ on: "Walk", sections: [{ name: "", about: "", steps: [step("Walk", { commands: ["start"], parts })] }] });
    const lines = [...document.querySelectorAll(".part")].map((it) => it.textContent);
    expect(lines).toEqual(["1 start", "Go to the well2 go well", "Look", "Again3 moon4 sun"]);
    await user.keyboard("3");
    expect(writeText).toHaveBeenCalledWith("moon");
  });

  it("takes you to where the step's note was made, and closes", async () => {
    const note = { text: "The bench blocks the door", status: "check", fix: "Moved the bench", place: { goThere: "go 1 2 3" } };
    const checks = { project: "Lantern", id: "bench", folder: "C:\\bench", unreadable: "", note } as unknown as NoteView["checks"];
    notes.takeMeThere.mockRejectedValueOnce("Lantern didn't answer.");
    const user = await open({ on: "The bench" }, { checks, running: [{ project: "Lantern", version: "", takesYouThere: true }] });
    await user.keyboard("t");
    expect((await screen.findByRole("alert")).textContent).toBe("Lantern didn't answer.");
    expect(screen.getByRole("button", { name: "T Go there" }).getAttribute("aria-busy")).toBe("false");
    expect(notes.discardNote).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "T Go there" }));
    await waitFor(() => expect(notes.discardNote).toHaveBeenCalled());
    expect(notes.takeMeThere).toHaveBeenLastCalledWith({ project: "Lantern", id: "bench" }, false);
    expect(writeText).not.toHaveBeenCalled();
  });

  it("copies the way there for an app that can't go by itself", async () => {
    const note = { text: "The bench blocks the door", status: "new", place: { goThere: "go 1 2 3" } };
    const checks = { project: "Lantern", id: "bench", folder: "C:\\bench", unreadable: "", note } as unknown as NoteView["checks"];
    const user = await open({ on: "The bench" }, { checks, running: [{ project: "Lantern", version: "1.4", takesYouThere: false }] });
    await user.keyboard("t");
    expect(writeText).toHaveBeenCalledWith("go 1 2 3");
    await waitFor(() => expect(notes.discardNote).toHaveBeenCalled());
    expect(notes.takeMeThere).not.toHaveBeenCalled();
  });

  it("says when the app is older than the plan", async () => {
    await open({}, { version: "0.4.11" });
    expect(screen.getByRole("alert").textContent).toBe("This is 0.4.11, and the plan is for 0.4.12.");
  });

  it.each(["0.5", "0.4.13", "nightly"])("says when the app is %j, which is another version", async (version) => {
    await open({}, { version });
    expect(screen.getByRole("alert").textContent).toBe(`This is ${version}, and the plan is for 0.4.12.`);
  });

  it("says when the game is another version, also with another app in front", async () => {
    await open({}, { running: [{ project: "Lantern", version: "0.4.13" }, { project: "Garden", version: "2" }] });
    expect(screen.getByRole("alert").textContent).toBe("You're running 0.4.13, and the plan is for 0.4.12.");
  });

  it.each(["0.4.12", "0.4.12.28", ""])("says nothing when the app is %j", async (version) => {
    await open({}, { version });
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("has a key for the first nine commands, and 0 for each of the others in turn", async () => {
    const commands = Array.from({ length: 12 }, (_, index) => `lamp ${index + 1}`);
    const user = await open({ sections: [{ name: "", about: "", steps: [step("Build it", { commands })] }] });
    const keys = () => [...document.querySelectorAll(".command")].map((it) => it.querySelector("kbd")?.textContent ?? "");
    expect(keys()).toEqual(["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "", ""]);
    await user.keyboard("9");
    expect(writeText).toHaveBeenLastCalledWith("lamp 9");
    for (const command of ["lamp 10", "lamp 11", "lamp 12", "lamp 10"]) {
      await user.keyboard("0");
      await vi.waitFor(() => expect(writeText).toHaveBeenLastCalledWith(command));
    }
    expect(keys().slice(9)).toEqual(["", "0", ""]);
    // A click is for any of them.
    await user.click(screen.getByText("lamp 12"));
    await vi.waitFor(() => expect(writeText).toHaveBeenLastCalledWith("lamp 12"));
  });
});
