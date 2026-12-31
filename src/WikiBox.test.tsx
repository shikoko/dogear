import { act, cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { NoteView, OnWiki } from "./api";
import { NoteBox } from "./NoteBox";
import { action, NO_WIKI, page, section } from "./testWiki";

const app = vi.hoisted(() => ({
  noteBox: vi.fn(),
  discardNote: vi.fn(),
  fitNote: vi.fn(),
  saveNote: vi.fn(),
  onNoteBox: vi.fn(),
  onChanged: vi.fn(),
  notes: vi.fn(),
  runInApp: vi.fn(),
  takeMeTo: vi.fn(),
}));
vi.mock("./api", () => app);
const plans = vi.hoisted(() => ({ writeOnStep: vi.fn(), backToStep: vi.fn() }));
vi.mock("./planApi", () => plans);
const api = vi.hoisted(() => ({ pages: vi.fn(), openPage: vi.fn(), turnPage: vi.fn(), choosePage: vi.fn(), noteIsAbout: vi.fn() }));
vi.mock("./wikiApi", () => api);
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset:${path}` }));

const MILL = page("mill", {
  title: "The mill",
  kind: "Places",
  version: "0.5",
  where: "Harbour",
  about: "[[ana|Ana]] looks after it.",
  sections: [section("Quick actions", { what: "actions", actions: [action("Fill it", ["go mill", "mill fill"]), action("Start over", ["mill reset"], "Start over?")] })],
});
const PAGES = [page("ana", { title: "Ana", kind: "People" }), MILL, page("shed", { title: "The shed", kind: "Places", archived: true }), page("red", { title: "Red", project: "Paint" })];

let view: NoteView;
/** What the app does when it tells the box to look again. */
const again = () => act(async () => (app.onNoteBox.mock.calls.at(-1)?.[0] as () => void)());

beforeEach(() => {
  for (const command of [...Object.values(app), ...Object.values(plans), ...Object.values(api)]) command.mockReset().mockResolvedValue(undefined);
  Element.prototype.scrollIntoView = vi.fn();
  app.noteBox.mockImplementation(async () => view);
  for (const listen of [app.onNoteBox, app.onChanged]) listen.mockResolvedValue(() => {});
  app.notes.mockResolvedValue([{ project: "Lantern", id: "a", note: { text: "It squeaks", status: "new", page: "mill" } }]);
  api.pages.mockResolvedValue(PAGES);
});
afterEach(cleanup);

async function open(wiki: Partial<OnWiki> | null, box: Partial<NoteView> = {}) {
  view = {
    number: 1, exe: "lantern.exe", window: "Lantern", project: "Lantern", projects: [], video: false, shortcut: "Alt+Q", again: true, picture: "", pictureSize: null, strip: [], seconds: 10, problem: "",
    step: "", aside: false, wrong: false, back: !!wiki, talk: false, version: "", planShortcut: "", ...NO_WIKI, wikiShortcut: "Alt+X", plan: null, checks: null, notes: [], made: [], running: [], offline: false, free: false,
    wiki: wiki && { project: "Lantern", page: "", area: "", ...wiki },
    ...box,
  };
  const user = userEvent.setup();
  render(<NoteBox />);
  await screen.findByRole("main");
  return user;
}
const rows = () => within(screen.getByRole("main")).getAllByRole("button").map((it) => it.title).filter(Boolean);

describe("the wiki over the app", () => {
  it("is a list that you type in, with the pages of where you are first", async () => {
    const user = await open({ area: "harbour" });
    const find = await screen.findByRole("textbox", { name: "Find a page" });
    expect(document.activeElement).toBe(find);
    expect(rows()).toEqual(["The mill", "Ana"]);
    await user.keyboard("{ArrowDown}{ArrowUp}{ArrowDown}{Enter}");
    expect(api.turnPage).toHaveBeenLastCalledWith("Lantern", "ana");
    expect(await screen.findByText("Ana")).toBeTruthy();
    await user.keyboard("/mill{Enter}");
    expect(api.turnPage).toHaveBeenLastCalledWith("Lantern", "mill");
    expect(await screen.findByText("It squeaks")).toBeTruthy();
  });

  it("empties the field with Escape before it closes", async () => {
    const user = await open({});
    await user.type(await screen.findByRole("textbox"), "mil");
    expect(rows()).toEqual(["The mill"]);
    await user.keyboard("{Escape}");
    expect(rows()).toHaveLength(2);
    expect(app.discardNote).not.toHaveBeenCalled();
    await user.keyboard("{Escape}");
    expect(app.discardNote).toHaveBeenCalled();
  });

  it("has a page's place on T and its buttons on their numbers, and stays open", async () => {
    const user = await open({ page: "mill" }, { running: [{ project: "Lantern", version: "0.4" }] });
    await screen.findByText("The mill");
    expect(screen.getByRole("alert").textContent).toContain("Its buttons may not work there yet.");
    await user.keyboard("t");
    await waitFor(() => expect(app.takeMeTo).toHaveBeenCalledWith("Lantern", "go mill", true));
    app.runInApp.mockRejectedValueOnce("The mill is full");
    await user.keyboard("1");
    expect(await screen.findByText("The mill is full")).toBeTruthy();
    await user.keyboard("2");
    expect(screen.getByText("Start over?")).toBeTruthy();
    // It's only the answer to the question, and the box stays.
    await user.keyboard("{Escape}");
    expect(screen.queryByText("Start over?")).toBeNull();
    await user.keyboard("2y");
    await waitFor(() => expect(app.runInApp).toHaveBeenLastCalledWith("Lantern", "mill reset", true));
    expect(app.discardNote).not.toHaveBeenCalled();
  });

  it("goes back the way you came, and on to a note", async () => {
    const user = await open({ page: "mill" });
    await user.click(await screen.findByRole("link", { name: "Ana" }));
    expect(api.turnPage).toHaveBeenLastCalledWith("Lantern", "ana");
    await user.keyboard("{ArrowLeft}");
    expect(api.turnPage).toHaveBeenLastCalledWith("Lantern", "mill");
    await user.keyboard("w");
    expect(plans.writeOnStep).toHaveBeenCalled();
    view = { ...view, wiki: null, page: "mill", pageTitle: "The mill", pagesOf: "Lantern" };
    await again();
    await user.keyboard("{Escape}");
    expect(plans.backToStep).toHaveBeenCalled();
  });

  it("chooses another page for a note, and keeps what you typed", async () => {
    const user = await open(null, { page: "mill", pageTitle: "The mill", pagesOf: "Lantern" });
    await user.type(screen.getByRole("textbox"), "Too loud");
    await user.click(screen.getByRole("button", { name: /The mill/ }));
    expect(api.choosePage).toHaveBeenCalledWith(true);
    view = { ...view, choosing: true };
    await again();
    await screen.findByTitle("Ana");
    expect(screen.getByTitle("The mill").getAttribute("aria-current")).toBe("true");
    expect(rows()).not.toContain("Red");
    await user.click(screen.getByRole("button", { name: "No page" }));
    expect(api.noteIsAbout).toHaveBeenLastCalledWith("");
    await user.keyboard("{Escape}");
    expect(api.choosePage).toHaveBeenLastCalledWith(false);
    view = { ...view, choosing: false, page: "", pageTitle: "" };
    await again();
    expect(screen.getByRole("button", { name: /Add a page/ })).toBeTruthy();
    expect((document.activeElement as HTMLTextAreaElement).value).toBe("Too loud");
  });
});
