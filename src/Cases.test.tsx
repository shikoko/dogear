import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Case } from "./caseApi";
import { Cases } from "./Cases";
import { Known } from "./Known";
import { keyOf } from "./lib/cases";
import { failed, passed, testCase } from "./testCases";
import { plan } from "./testPlan";
import { page } from "./testWiki";
import { WayBack } from "./useBack";
import { useCaseLook } from "./useCaseList";

const api = vi.hoisted(() => ({ startCases: vi.fn(), labelCase: vi.fn(), testCaseAgain: vi.fn(), putCaseBack: vi.fn(), deleteCase: vi.fn() }));
vi.mock("./caseApi", () => api);
vi.mock("./api", () => ({}));
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => path }));

const LAMP = testCase("lamp", { title: "The dark lamp", part: "Lamps", about: "Ana", pages: ["ana"], results: [passed("0.4.9", "2026-12-30T10:00:00Z")], state: "again", why: "Lamps burn slower now.", marked: true });
const LOAF = testCase("loaf", { title: "A loaf for the cat", type: "Interaction", part: "Shops", results: [failed("0.4.12", "2026-12-31T10:00:00Z", { notes: ["1"] }), passed("0.4.10", "2026-12-29T10:00:00Z")] });
const WELL = testCase("well", { title: "The humming well" });
const OLD = testCase("ferry", { title: "Take the ferry", archived: true });
const PAGES = [page("ana", { title: "Ana" }), page("mill", { title: "The mill" })];
const PLAN = plan();

const change = async (asked: Promise<void>) => {
  await asked;
  return true;
};
const onPlan = vi.fn();
const onRun = vi.fn();
const onBare = vi.fn();
const onPage = vi.fn();

function show(cases: Case[] = [LAMP, LOAF, WELL, OLD], open = "") {
  function Shown() {
    const [on, setOn] = useState(open);
    const [look, onLook] = useCaseLook();
    return (
      <Known names={{}} shared={[]} pages={PAGES} onPage={onPage}>
        <WayBack value={on ? { to: "Test cases", onBack: () => setOn("") } : null}>
          <Cases cases={cases} pages={PAGES} one={cases.find((it) => keyOf(it) === on)} onOpen={(it) => setOn(keyOf(it))} look={look} onLook={onLook} running={[]} change={change} notes={[]} plans={[]} onPlan={onPlan} onRun={onRun} onNote={vi.fn()} onBare={onBare} />
        </WayBack>
      </Known>
    );
  }
  render(<Shown />);
  const user = userEvent.setup();
  return { user, press: (name: string | RegExp) => user.click(screen.getByRole("button", { name })) };
}
const titles = () => [...document.querySelectorAll(".case-table li b")].map((it) => it.textContent);
const groups = () => [...document.querySelectorAll(".case-table h2")].map((it) => it.textContent);

beforeEach(() => {
  for (const command of [...Object.values(api), onPlan, onRun, onBare, onPage]) command.mockReset().mockResolvedValue(undefined);
  api.startCases.mockResolvedValue(PLAN);
  localStorage.clear();
  Element.prototype.scrollIntoView = vi.fn(async () => {});
});
afterEach(cleanup);

describe("the test cases", () => {
  it("begin with what needs you, and go by anything else", async () => {
    const { user, press } = show();
    expect(groups()).toEqual(["Test again1", "Failed1", "Never tested1"]);
    await press("Filter");
    await user.click(within(screen.getByRole("region", { name: "In groups by" })).getByRole("button", { name: "Type" }));
    expect(groups()).toEqual(["Interaction1", "Quest2"]);
    await user.click(within(document.querySelector<HTMLElement>(".case-table header")!).getByRole("button", { name: "Last worked in" }));
    await user.type(screen.getByRole("textbox", { name: "Find a test case" }), "lamp");
    expect(titles()).toEqual(["The dark lamp"]);
  });

  it("are tested together: all you see, or the ones you tick", async () => {
    const { user, press } = show();
    await user.click(screen.getByRole("checkbox", { name: "The humming well" }));
    await user.click(screen.getByRole("checkbox", { name: "A loaf for the cat" }));
    await press("Test the 2 you ticked");
    expect(api.startCases).toHaveBeenLastCalledWith("Lantern", ["loaf", "well"]);
    expect(onPlan).toHaveBeenCalledWith(PLAN);
    // The ticks are used up.
    await press("Test these 3");
    expect(api.startCases).toHaveBeenLastCalledWith("Lantern", ["lamp", "loaf", "well"]);
  });

  it("aren't tested together from two projects", () => {
    show([LAMP, { ...WELL, project: "Town" }]);
    expect(screen.queryByRole("button", { name: /^Test these/ })).toBeNull();
    expect(screen.getByText("Choose one project to test them.")).toBeTruthy();
  });

  it("say which pages of the wiki have none", async () => {
    const { press } = show();
    await press("Filter");
    await press("Wiki page");
    await press("1 page has no test cases");
    expect(onBare).toHaveBeenCalled();
  });

  it("keep the ones that were taken out, to put back", async () => {
    const { press } = show();
    expect(screen.queryByText("Take the ferry")).toBeNull();
    await press(/^Taken out/);
    await press(/^Take the ferry/);
    expect(screen.queryByRole("button", { name: "Test this" })).toBeNull();
    await press("Put it back");
    expect(api.putCaseBack).toHaveBeenCalledWith(OLD);
  });
});

describe("a test case", () => {
  it("shows every time it was tested, and links to its page", async () => {
    const { press } = show(undefined, "Lantern/loaf");
    const history = within(screen.getByRole("heading", { name: "Last worked in 0.4.10" }).closest("section")!);
    expect(history.getAllByText(/^(Passed|Failed)$/).map((it) => it.textContent)).toEqual(["Failed", "Passed"]);
    expect(history.getByText("It's dark")).toBeTruthy();
    await press("Test cases");
    await press(/^The dark lamp/);
    await press("Ana");
    expect(onPage).toHaveBeenCalledWith(PAGES[0]);
  });

  it("is marked to be tested again, and the mark is taken away", async () => {
    const { user, press } = show(undefined, "Lantern/loaf");
    await press("Mark to test again");
    await user.keyboard("The oven is new{Enter}");
    expect(api.testCaseAgain).toHaveBeenLastCalledWith(LOAF, "The oven is new");
    await press("Test cases");
    await press(/^The dark lamp/);
    expect(screen.getByText("Lamps burn slower now.")).toBeTruthy();
    await press("It doesn't need it");
    expect(api.testCaseAgain).toHaveBeenLastCalledWith(LAMP, "");
  });

  it("gets your own labels", async () => {
    const { user, press } = show(undefined, "Lantern/lamp");
    await press("Change");
    await press("Interaction");
    expect(api.labelCase).toHaveBeenLastCalledWith(LAMP, { type: "Interaction" });
    // It always has a type, but not always a person or place.
    await press("Quest");
    expect(api.labelCase).toHaveBeenCalledTimes(1);
    await user.click(within(screen.getByRole("region", { name: "Person or place" })).getByRole("button", { name: "Ana" }));
    expect(api.labelCase).toHaveBeenLastCalledWith(LAMP, { about: "" });
    await user.type(screen.getByRole("textbox", { name: "Find a page" }), "mill{Enter}");
    expect(api.labelCase).toHaveBeenLastCalledWith(LAMP, { pages: ["ana", "mill"] });
    await user.type(screen.getByRole("textbox", { name: "Another part" }), "Roof");
    await user.type(screen.getByRole("textbox", { name: "Another type" }), "Sound{Enter}");
    expect(api.labelCase).toHaveBeenLastCalledWith(LAMP, { part: "Roof", type: "Sound" });
    expect(screen.getByRole("button", { name: "Change" })).toBeTruthy();
  });
});
