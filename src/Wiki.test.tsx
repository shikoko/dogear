import { cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Listed, Running } from "./api";
import type { Case } from "./caseApi";
import { bareOf } from "./lib/cases";
import { keyOf } from "./lib/wiki";
import { passed, testCase } from "./testCases";
import { plan, step } from "./testPlan";
import { goBack } from "./testWays";
import { action, page, section } from "./testWiki";
import { WayBack } from "./useBack";
import { Wiki } from "./Wiki";
import type { Page } from "./wikiApi";
import { type WikiLook, WikiPage } from "./WikiPage";

const app = vi.hoisted(() => ({ runInApp: vi.fn(), takeMeTo: vi.fn() }));
vi.mock("./api", () => app);
const api = vi.hoisted(() => ({ openPage: vi.fn(), noteOnPage: vi.fn(), testPage: vi.fn(), putPageBack: vi.fn(), deletePage: vi.fn(), pageInNotebook: vi.fn() }));
vi.mock("./wikiApi", () => api);
const startCases = vi.hoisted(() => vi.fn());
vi.mock("./caseApi", () => ({ startCases }));
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => `asset:${path}` }));

const MILL = page("mill", {
  title: "The mill",
  kind: "Places",
  version: "0.5",
  where: "Harbour",
  about: "It turns day and night. [[ana|Ana]] looks after it, and [[ghost]] at night.",
  links: ["ana", "ghost"],
  sections: [
    section("How it goes", { what: "steps", steps: [{ name: "", about: "", steps: [step("Carry a sack up")] }] }),
    section("Quick actions", { what: "actions", actions: [action("Fill it", ["go mill", "mill fill", "mill turn"]), action("Start over", ["mill reset"], "Your flour will be gone. Start over?")] }),
  ],
});
const ANA = page("ana", { title: "Ana", kind: "People", isNew: true, deadEnd: true });
const OLD = page("shed", { title: "The shed", kind: "Places", archived: true });

const change = async (asked: Promise<void>) => {
  await asked;
  return true;
};
const onPlan = vi.fn();
const onNote = vi.fn();
const onCase = vi.fn();

function show({ open = "", pages = [ANA, MILL, OLD], running = [], notes = [], cases = [] }: { open?: string; pages?: Page[]; running?: Running[]; notes?: Listed[]; cases?: Case[] } = {}) {
  function Shown() {
    const [on, setOn] = useState(open);
    const [look, onLook] = useState<WikiLook>({ only: null, said: "" });
    const one = pages.find((it) => keyOf(it) === on);
    const onOpen = (it: Page) => setOn(keyOf(it));
    return (
      <WayBack value={one ? { to: "Wiki", onBack: () => setOn("") } : null}>
        {one ? (
          <Wiki key={on} page={one} pages={pages} running={running} change={change} onOpen={onOpen} notes={notes} plans={[]} onNote={onNote} onPlan={onPlan} cases={cases} onCase={onCase} />
        ) : (
          <WikiPage pages={pages} bare={bareOf(pages, cases)} mixed={false} look={look} onLook={onLook} onOpen={onOpen} />
        )}
      </WayBack>
    );
  }
  render(<Shown />);
  return userEvent.setup();
}
const list = () => within(screen.getByRole("main"));
const rows = () => [...document.querySelectorAll<HTMLElement>(".page-row")].map((it) => it.title);
const title = () => screen.getByRole("heading", { level: 1 }).textContent;

beforeEach(() => {
  for (const command of [...Object.values(app), ...Object.values(api), onPlan, onNote]) command.mockReset().mockResolvedValue(undefined);
});
afterEach(cleanup);

describe("a project's wiki", () => {
  it("begins with what's new, finds a page while you type, and goes on by its links", async () => {
    const user = show();
    expect([...document.querySelectorAll(".page-cards strong")].map((it) => it.textContent)).toEqual(["Ana"]);
    expect(rows()).toEqual(["Ana", "The mill"]);
    await user.keyboard("/turns");
    expect(rows()).toEqual(["The mill"]);
    await user.keyboard("{Enter}");
    expect(title()).toBe("The mill");
    expect(api.pageInNotebook).toHaveBeenLastCalledWith({ project: "Lantern", name: "mill" });
    expect(screen.getByText("not written yet").parentElement?.textContent).toContain("ghost");
    await user.click(screen.getByRole("link", { name: "Ana" }));
    expect(title()).toBe("Ana");
    expect(api.openPage).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("link", { name: "The mill" })).toBeTruthy();
    // What you typed is still there.
    await goBack(user);
    expect(rows()).toEqual(["The mill"]);
  });

  it("shows only the dead ends, and keeps what was taken out apart", async () => {
    const user = show();
    await user.click(list().getByRole("button", { name: /^Dead ends/ }));
    expect(rows()).toEqual(["Ana"]);
    await user.click(list().getByRole("button", { name: /^Dead ends/ }));
    expect(rows()).toEqual(["Ana", "The mill"]);
    await user.click(list().getByRole("button", { name: /^Taken out/ }));
    await user.click(list().getByTitle("The shed"));
    await user.click(screen.getByRole("button", { name: "Put it back" }));
    expect(api.putPageBack).toHaveBeenCalledWith(OLD);
  });
});

describe("a page", () => {
  it("does a button's lines in order, says that it worked, and is ready again", async () => {
    const user = show({ open: "Lantern/mill" });
    let answer = () => {};
    app.runInApp.mockImplementationOnce(() => new Promise<void>((done) => (answer = done)));
    await user.keyboard("1");
    expect(app.takeMeTo).toHaveBeenCalledWith("Lantern", "go mill", false);
    await waitFor(() => expect(app.runInApp).toHaveBeenCalledWith("Lantern", "mill fill", false));
    expect(app.runInApp).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("button", { name: "Fill it is running" })).toBeTruthy();
    answer();
    expect(await screen.findByRole("button", { name: "Fill it worked" })).toBeTruthy();
    expect(app.runInApp).toHaveBeenLastCalledWith("Lantern", "mill turn", false);
    expect(await screen.findByRole("button", { name: /^Fill it$/ }, { timeout: 2500 })).toBeTruthy();
  });

  it("stops at the first that fails, and says why", async () => {
    const user = show({ open: "Lantern/mill" });
    app.runInApp.mockRejectedValueOnce("The mill is full");
    await user.click(screen.getByRole("button", { name: "Fill it" }));
    expect((await screen.findByRole("alert")).textContent).toBe("Fill it: The mill is full");
    expect(app.runInApp).toHaveBeenCalledTimes(1);
    await user.keyboard("t");
    await waitFor(() => expect(app.takeMeTo).toHaveBeenCalledTimes(2));
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("asks first if you're sure, and only then tells the app so", async () => {
    const user = show({ open: "Lantern/mill" });
    await user.keyboard("2");
    expect(screen.getByText("Your flour will be gone. Start over?")).toBeTruthy();
    await user.keyboard("1");
    await user.keyboard("n");
    expect(app.runInApp).not.toHaveBeenCalled();
    await user.keyboard("2");
    await user.keyboard("y");
    await waitFor(() => expect(app.runInApp).toHaveBeenCalledWith("Lantern", "mill reset", true));
  });

  it("says what changed since you were there, and if you run an older version", async () => {
    show({ open: "Lantern/mill", pages: [{ ...MILL, news: [{ words: "It stops on Sundays", at: "1" }] }], running: [{ project: "Lantern", version: "0.4.9" }] });
    expect(screen.getByText("It stops on Sundays")).toBeTruthy();
    expect(screen.getByText(/You're running 0\.4\.9, and this page is about 0\.5\./)).toBeTruthy();
    await waitFor(() => expect(api.openPage).toHaveBeenCalled());
  });

  it("makes a test plan of its steps, and takes a note", async () => {
    const made = plan({ name: "made" });
    api.testPage.mockResolvedValue(made);
    const user = show({ open: "Lantern/mill" });
    await user.click(screen.getByRole("button", { name: "Test this" }));
    await waitFor(() => expect(onPlan).toHaveBeenCalledWith(made));
    await user.keyboard("w");
    await user.type(screen.getByPlaceholderText("What's wrong?"), "It squeaks{Enter}");
    expect(api.noteOnPage.mock.calls[0]?.slice(1)).toEqual(["It squeaks"]);
  });

  it("shows a page's test cases, tests them, and finds the pages without any", async () => {
    const lamp = testCase("lamp", { title: "Light the mill", pages: ["mill"], results: [passed("0.4.9", "1")] });
    const sack = testCase("sack", { title: "Carry a sack", pages: ["mill"], state: "again", why: "The stairs are new." });
    const made = plan();
    startCases.mockResolvedValue(made);
    const user = show({ open: "Lantern/mill", cases: [lamp, sack] });
    const its = within(screen.getByRole("heading", { name: "Test cases" }).closest("section")!);
    expect(its.getAllByRole("button").map((it) => it.textContent?.trim())).toEqual(["Test these 2", "Carry a sackThe stairs are new.Never worked yet", "Light the millLast worked in 0.4.9"]);
    await user.click(its.getByRole("button", { name: "Test these 2" }));
    expect(startCases).toHaveBeenCalledWith("Lantern", ["sack", "lamp"]);
    expect(onPlan).toHaveBeenCalledWith(made);
    await user.click(its.getByRole("button", { name: /^Light the mill/ }));
    expect(onCase).toHaveBeenCalledWith(lamp);
    await goBack(user);
    await user.click(screen.getByRole("button", { name: /^No test cases/ }));
    expect(rows()).toEqual(["Ana"]);
    await user.click(list().getByTitle("Ana"));
    expect(screen.getByText("None yet. Claude writes them when you ask.")).toBeTruthy();
  });
});
