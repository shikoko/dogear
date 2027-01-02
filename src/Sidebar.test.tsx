import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";
import type { Listed, Status } from "./api";
import type { Film } from "./filmApi";
import { firstTab, type Its, needsOf, placesOf } from "./lib/menu";
import { Sidebar } from "./Sidebar";
import { testCase } from "./testCases";
import { plan } from "./testPlan";
import { page } from "./testWiki";

vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => path }));
afterEach(cleanup);

const note = (status: Status) => ({ project: "Lantern", id: status, unreadable: "", note: { text: status, status } }) as unknown as Listed;
const film = (name: string, rightAt = ""): Film =>
  ({ project: "Lantern", name, folder: "", title: name, versions: [{ file: "1.mp4", at: "", look: "", frame: 0, rightAt }], unreadable: "" }) as unknown as Film;
const NOTHING: Its = { notes: [], plans: [], films: [], pages: [], cases: [], isOne: false };

it("only has the places, with a number where something needs you", async () => {
  const its: Its = {
    notes: [note("check"), note("new"), note("fixed")],
    // A round is one of them, and a plan that you ended isn't any.
    plans: [plan({ name: "a", round: "Big" }), plan({ name: "b", round: "Big" }), plan({ name: "c" }), plan({ name: "d", ended: true })],
    films: [film("Rain"), film("Snow", "2026")],
    pages: [page("ana", { isNew: true }), page("mill"), page("old", { isNew: true, archived: true })],
    cases: [testCase("lamp", { state: "again", why: "New lamps" }), testCase("well")],
    isOne: true,
  };
  const onGo = vi.fn();
  render(
    <Sidebar at="plans" places={placesOf(its)} needs={needsOf(its, its.notes)} onGo={onGo}>
      {null}
    </Sidebar>,
  );
  expect(screen.getAllByRole("button").map((it) => it.textContent?.trim())).toEqual(["Home", "Notes 1", "Test plans 2", "Films 1", "Wiki 1", "Test cases 1", "People", "Statistics"]);
  expect(screen.getByRole("button", { name: /^Test plans/ }).getAttribute("aria-pressed")).toBe("true");
  await userEvent.click(screen.getByRole("button", { name: /^Films/ }));
  expect(onGo).toHaveBeenCalledWith("films");
});

it("leaves out what's only there once Claude sends something", () => {
  expect(placesOf(NOTHING)).toEqual(["home", "notes", "plans", "statistics"]);
});

it("lists the notes to check first, or else the ones you looked at last", () => {
  expect(firstTab([note("check"), note("new")], "new")).toBe("check");
  expect(firstTab([note("fixed"), note("new")], "fixed")).toBe("fixed");
  expect(firstTab([note("fixed"), note("claude")], "check")).toBe("claude");
  expect(firstTab([], "check")).toBe("check");
});
