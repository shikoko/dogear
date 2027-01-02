import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { testCase } from "../testCases";
import { page, section } from "../testWiki";
import { Phone } from "./Phone";
import { note, type Said, serverWith } from "./testPhone";

// As in the page (cloud/page/vite.config.ts).
vi.mock("@tauri-apps/api/core", () => import("./tauri"));
vi.mock("@tauri-apps/api/event", () => import("./events"));

const NOTES = [note("door", "The door is stuck"), note("lamp", "The lamp is out"), note("cat", "The cat is blue")];
const press = (name: string | RegExp) => userEvent.click(screen.getByRole("button", { name }));
const title = () => screen.getByRole("heading", { level: 1 }).textContent;
const OUT = () => ({ status: 401, said: { out: true } });

/** With the bar at the bottom. What waits there is in front of its name. */
const go = async (place: string) => userEvent.click(await screen.findByRole("button", { name: new RegExp(`^(\\d+ )?${place}$`) }));

/** Opens Dogear, and the first note to check. */
async function check() {
  render(<Phone />);
  await userEvent.click(await screen.findByRole("button", { name: /^Check / }));
}

beforeEach(() => {
  localStorage.clear();
  history.replaceState(null, "", "/phone");
  Element.prototype.scrollIntoView = vi.fn();
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

it("goes on to the next note, and takes an answer back", async () => {
  const server = serverWith({ notes: NOTES });
  await check();
  expect(title()).toBe("The door is stuck");
  expect(screen.getByText("1 of 3")).toBeTruthy();
  await press("Fixed");
  expect(title()).toBe("The lamp is out");
  expect(screen.getByRole("status").textContent).toBe("Fixed: The door is stuck");
  await press("Undo");
  expect(title()).toBe("The door is stuck");
  await vi.waitFor(() =>
    expect(server.did()).toEqual([
      { project: "Town", what: "fixed", id: "door", fix: "Fixed door" },
      { project: "Town", what: "take-back", id: "door" },
    ]),
  );
});

it("sends what's still wrong, and keeps the words until then", async () => {
  const server = serverWith({ notes: NOTES });
  server.answers.do = () => ({ status: 409, said: { problem: "Somebody answered it already." } });
  await check();
  await press("Still wrong");
  await userEvent.type(screen.getByRole("textbox"), "Now it squeaks");
  await press("Send back to Claude");
  expect((await screen.findByRole("alert")).textContent).toBe("Somebody answered it already.");
  // The iPhone closed Dogear meanwhile.
  cleanup();
  history.replaceState(null, "");
  delete server.answers.do;
  await check();
  expect((screen.getByRole("textbox") as HTMLTextAreaElement).value).toBe("Now it squeaks");
  await press("Send back to Claude");
  await vi.waitFor(() => expect(title()).toBe("The lamp is out"));
  expect(server.did().at(-1)).toEqual({ project: "Town", what: "still-wrong", id: "door", fix: "Fixed door", text: "Now it squeaks" });
  expect(Object.keys(localStorage)).toEqual(["was-in"]);
});

it("asks again as the same thing when nobody answers, and puts the note back if it can't be sent", async () => {
  const server = serverWith({ notes: NOTES });
  await check();
  vi.useFakeTimers();
  server.answers.do = () => "offline";
  server.answers.look = () => "offline";
  fireEvent.click(screen.getByRole("button", { name: "Fixed" }));
  expect(title()).toBe("The lamp is out");
  await act(() => vi.advanceTimersByTimeAsync(5000));
  expect(screen.getByRole("alert").textContent).toContain("There's no internet, so it isn't sent yet.");
  const all = server.asked.filter(([what]) => what === "do").map(([, { once }]) => once);
  expect(all).toHaveLength(3);
  expect(new Set(all).size).toBe(1);
  // It waits for you again, and there's nothing to take back.
  expect(screen.getByText("2 of 3")).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Undo" })).toBeNull();
  expect(screen.getByText(/^No internet. What you see is from/)).toBeTruthy();
});

it("doesn't show how it was before your answer", async () => {
  const server = serverWith({ notes: NOTES });
  await check();
  let say: (said: Said) => void = () => {};
  server.answers.look = () => new Promise<Said>((done) => (say = done));
  act(() => void window.dispatchEvent(new Event("online")));
  await vi.waitFor(() => expect(server.asked.at(-1)?.[0]).toBe("look"));
  const before = server.look;
  delete server.answers.look;
  server.look = { ...before, seen: { ...before.seen!, notes: NOTES.slice(1) } };
  await press("Fixed");
  await act(async () => say({ status: 200, said: before }));
  expect(screen.getByText("1 of 2")).toBeTruthy();
});

it("makes a note, and says where it is", async () => {
  const server = serverWith({ notes: NOTES });
  server.answers.do = () => ({ status: 200, said: { id: "new" } });
  render(<Phone />);
  await go("Notes");
  await press("New note");
  expect(screen.getByRole("button", { name: "Save" })).toHaveProperty("disabled", true);
  await userEvent.type(screen.getByRole("textbox"), "The sign is upside down");
  server.look = { ...server.look, seen: { ...server.look.seen!, notes: [note("new", "The sign is upside down", { status: "new", fix: "" }), ...NOTES] } };
  await press("Save");
  await vi.waitFor(() => expect(within(screen.getByRole("list")).getAllByRole("button")).toHaveLength(1));
  const [{ at, ...made }] = server.did();
  expect(made).toEqual({ project: "Town", what: "note", text: "The sign is upside down" });
  expect(at).toMatch(/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d[+-]\d\d:\d\d$/);
});

it("says who made a note, where more than one person is in the project", async () => {
  const by = [note("door", "The door is stuck", { by: 2 })];
  serverWith({ notes: by }, { people: [{ number: 1, name: "Ana" }, { number: 2, name: "Tom" }] });
  await check();
  expect(screen.getByText("Tom")).toBeTruthy();
});

it("only reads test cases and the wiki, and says which page you opened", async () => {
  const oil = page("oil", { project: "Town", title: "Lamp oil", isNew: true, sections: [section("", { text: "You press it." })] });
  const server = serverWith({ pages: [oil], cases: [testCase("sell", { project: "Town", title: "Sell a bottle" })] });
  render(<Phone />);
  await go("Cases");
  expect(screen.queryByRole("checkbox")).toBeNull();
  await press("Sell a bottle");
  expect(title()).toBe("Sell a bottle");
  await press("Test cases");
  await go("Wiki");
  await userEvent.click(screen.getAllByRole("button", { name: /Lamp oil/ })[0]);
  expect(screen.getByText("You press it.")).toBeTruthy();
  await vi.waitFor(() => expect(server.did()).toEqual([{ project: "Town", what: "page", name: "oil" }]));
});

it("goes back with a swipe, as the browser does", async () => {
  serverWith({ notes: NOTES });
  render(<Phone />);
  await go("Notes");
  await press(/The lamp is out/);
  expect(title()).toBe("The lamp is out");
  act(() => history.back());
  await vi.waitFor(() => expect(title()).toBe("Notes"));
});

it("shows nothing any more once the iPhone is taken out", async () => {
  const server = serverWith({ notes: NOTES });
  await check();
  await press("Still wrong");
  await userEvent.type(screen.getByRole("textbox"), "Secret");
  server.answers.look = OUT;
  act(() => void window.dispatchEvent(new Event("online")));
  expect(await screen.findByText("This iPhone was taken out")).toBeTruthy();
  expect(document.body.textContent).not.toContain("The door is stuck");
  expect(JSON.stringify({ ...localStorage })).not.toContain("Secret");
});
