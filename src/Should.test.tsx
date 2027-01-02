import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { Refused } from "./lib/refused";
import { PageSteps } from "./PageSteps";
import { StepBox } from "./StepBox";
import { part, plan, step } from "./testPlan";

const api = vi.hoisted(() => ({ runInApp: vi.fn(), checkInApp: vi.fn() }));
vi.mock("./api", () => api);
const plans = vi.hoisted(() => ({ backToApp: vi.fn(), answerStep: vi.fn() }));
vi.mock("./planApi", () => plans);

const writeText = vi.fn<(text: string) => Promise<void>>();
const COUNT = "bag count bread";
const buy = step("Buy a loaf", { parts: [part("do", "open the shop", ["shop open"]), part("check", "3", [COUNT])] });
const running = [{ project: "Lantern", version: "", runsCommands: ["shop", "bag"] }];
const onChanged = vi.fn(async () => {});

beforeEach(() => {
  for (const command of [...Object.values(api), ...Object.values(plans), writeText]) command.mockReset().mockResolvedValue(undefined);
  Element.prototype.scrollIntoView = vi.fn();
  localStorage.clear();
});
afterEach(cleanup);

function setUp() {
  const user = userEvent.setup();
  Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
  return user;
}
function box(checked?: ReturnType<typeof plan>["checked"], apps = running) {
  const user = setUp();
  const shows = plan({ on: buy.key, sections: [{ name: "", about: "", steps: [buy] }], ...(checked && { checked }) });
  render(<StepBox plan={shows} checks={null} version="" shortcut="Alt+A" running={apps} draft={undefined} onDraft={() => {}} fresh={false} onChanged={onChanged} onClose={() => {}} />);
  return user;
}
const says = () => document.querySelector(".should")?.textContent;

it("compares what the app says, and ticks nothing", async () => {
  api.checkInApp.mockResolvedValueOnce({ refused: null, said: "2", right: false }).mockResolvedValueOnce({ refused: null, said: "3", right: true });
  const user = box();
  expect(says()).toBe("It should say 3");
  await user.keyboard("2");
  expect((await screen.findByRole("status")).textContent).toBe("It said 2, and should say 3");
  expect(api.checkInApp).toHaveBeenCalledWith("Lantern", COUNT, "3", { plan: "rainy-evenings", step: "Buy a loaf" });
  await user.keyboard("2");
  await vi.waitFor(() => expect(says()).toBe("It said 3, as it should"));
  expect(api.runInApp).not.toHaveBeenCalled();
  expect(plans.answerStep).not.toHaveBeenCalled();
});

it("shows what it said before, until it can't run it any more", async () => {
  api.checkInApp.mockRejectedValueOnce(new Refused("You're in the main menu."));
  const user = box({ "Buy a loaf": [{ command: COUNT, should: "3", said: "", right: false }] });
  expect(says()).toBe("It said nothing, and should say 3");
  await user.keyboard("2");
  expect((await screen.findByRole("alert")).textContent).toContain("You're in the main menu. The command is copied");
  expect(says()).toBe("It should say 3");
});

it("only copies it if the app can't run it, and says what you should read then", async () => {
  const user = box(undefined, []);
  await user.keyboard("2");
  expect(writeText).toHaveBeenCalledWith(COUNT);
  expect(api.checkInApp).not.toHaveBeenCalled();
  expect(says()).toBe("It should say 3");
});

it("works on a page of the wiki, where nothing is kept", async () => {
  api.checkInApp.mockResolvedValue({ refused: null, said: "3", right: true });
  const user = setUp();
  render(<PageSteps project="Lantern" parts={[{ name: "", about: "", steps: [buy] }]} running={running} />);
  await user.click(screen.getByRole("button", { name: `Run ${COUNT} in the app` }));
  expect((await screen.findByRole("status")).textContent).toBe("It said 3, as it should");
  expect(api.checkInApp).toHaveBeenCalledWith("Lantern", COUNT, "3", undefined);
});

it("is only beside its own command, and not under the line before it", () => {
  setUp();
  const look = step("Look", { parts: [part("see", "Ana waves"), part("check", "3", [COUNT]), part("see", "she sits down")] });
  render(<PageSteps project="Lantern" parts={[{ name: "", about: "", steps: [look] }]} running={running} />);
  expect([...document.querySelectorAll(".should")].map((it) => it.closest(".line")?.querySelector("code")?.textContent)).toEqual([COUNT]);
});
