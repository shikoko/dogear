import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { Phone } from "./Phone";
import { note, serverWith } from "./testPhone";

// As in the page (cloud/page/vite.config.ts).
vi.mock("@tauri-apps/api/core", () => import("./tauri"));
vi.mock("@tauri-apps/api/event", () => import("./events"));

const NOTES = [note("door", "The door is stuck")];
const CODE = "0123456789abcdef0123456789abcdef";
const OUT = () => ({ status: 401, said: { out: true } });
const LOCKED = () => ({ status: 423, said: { locked: true } });
const heading = (name: string) => screen.findByRole("heading", { name });
const press = (name: string) => userEvent.click(screen.getByRole("button", { name }));

/** Opens it from the Home Screen, or in Safari. */
function open(hash = "", isHome = true) {
  history.replaceState(null, "", `/phone${hash}`);
  Object.defineProperty(navigator, "standalone", { value: isHome, configurable: true });
  render(<Phone />);
}

beforeEach(() => localStorage.clear());
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

it("tells anyone else nothing, and lets in who types the letters", async () => {
  const server = serverWith({ notes: NOTES });
  server.answers.look = OUT;
  open();
  await heading("This Dogear is private");
  server.answers.in = () => ({ status: 409, said: { problem: "That code isn't right." } });
  await userEvent.type(screen.getByRole("textbox"), "abcd-efgh");
  await press("Let me in");
  expect((await screen.findByRole("alert")).textContent).toBe("That code isn't right.");
  delete server.answers.in;
  delete server.answers.look;
  await press("Let me in");
  await heading("The door is stuck");
  expect(server.asked.filter(([what]) => what === "in").map(([, said]) => said)).toEqual([{ letters: "abcd-efgh" }, { letters: "abcd-efgh" }]);
});

it("only says that the code was scanned in Safari, and uses it on the Home Screen", async () => {
  const server = serverWith({ notes: NOTES });
  open(`#${CODE}`, false);
  await heading("Put Dogear on your iPhone");
  expect(server.asked).toEqual([["scanned", { code: CODE }]]);
  cleanup();
  server.asked.length = 0;
  let isIn = false;
  server.answers.look = () => (isIn ? { status: 200, said: server.look } : OUT());
  server.answers.in = () => ({ status: 200, said: { done: (isIn = true) } });
  open(`#${CODE}`);
  await heading("The door is stuck");
  expect(server.asked.map(([what]) => what)).toEqual(["look", "in", "look"]);
});

it("doesn't try an old code again after the iPhone was taken out", async () => {
  const server = serverWith({ notes: NOTES });
  open(`#${CODE}`);
  await heading("The door is stuck");
  cleanup();
  server.answers.look = OUT;
  server.asked.length = 0;
  open(`#${CODE}`);
  await heading("This iPhone was taken out");
  expect(server.asked.map(([what]) => what)).toEqual(["look"]);
});

it("is locked when you come back after 5 minutes, and not before", async () => {
  const server = serverWith({ notes: NOTES });
  server.look.me.locks = true;
  open();
  await heading("The door is stuck");
  const now = vi.spyOn(Date, "now");
  const away = (minutes: number) =>
    act(async () => {
      const at = Date.now();
      for (const state of ["hidden", "visible"]) {
        vi.spyOn(document, "visibilityState", "get").mockReturnValue(state as DocumentVisibilityState);
        document.dispatchEvent(new Event("visibilitychange"));
        now.mockReturnValue(at + minutes * 60_000);
      }
    });
  await away(4);
  await heading("The door is stuck");
  await away(6);
  await heading("Dogear is locked");
  expect(document.body.textContent).not.toContain("The door is stuck");
  vi.restoreAllMocks();
});

it("hears from the server that it's locked", async () => {
  const server = serverWith({ notes: NOTES });
  server.answers.look = LOCKED;
  open();
  await heading("Dogear is locked");
});

it("has nothing to show without the internet, and tries again", async () => {
  const server = serverWith({ notes: NOTES });
  server.answers.look = () => "offline";
  open();
  await heading("No internet");
  delete server.answers.look;
  await press("Try again");
  await heading("The door is stuck");
});

it("takes itself out", async () => {
  const server = serverWith({ notes: NOTES });
  open();
  await heading("The door is stuck");
  await press("This iPhone");
  server.answers.look = OUT;
  await press("Take it out");
  const sure = screen.queryByRole("button", { name: "Take it out" });
  if (sure) await userEvent.click(sure);
  await heading("This iPhone was taken out");
  expect(server.asked.some(([what]) => what === "out")).toBe(true);
});
