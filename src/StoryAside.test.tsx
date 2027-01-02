import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { StoryAside } from "./StoryAside";

const api = vi.hoisted(() => ({ bringStoryBack: vi.fn(), leaveStory: vi.fn() }));
vi.mock("./api", () => api);

const change = (asked: Promise<void>) => asked.then(() => true);
const show = (why = "") => render(<StoryAside aside={{ project: "Lantern", why }} change={change} />);

beforeEach(() => [api.bringStoryBack, api.leaveStory].forEach((command) => command.mockResolvedValue(undefined)));
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

it("brings your story back, and says so until it's there", async () => {
  let done = () => {};
  api.bringStoryBack.mockReturnValueOnce(new Promise<void>((is) => (done = is)));
  show();
  expect(screen.getByRole("status").textContent).toContain("A test run in Lantern was cut off, so your story is still put aside.");
  await userEvent.click(screen.getByRole("button", { name: "Bring it back" }));
  expect(api.bringStoryBack).toHaveBeenCalledExactlyOnceWith("Lantern");
  expect(screen.getByRole("status").textContent).toBe("Your story is coming back. Leave Lantern open.");
  await act(async () => done());
  expect(screen.getByRole("button", { name: "Bring it back" })).toBeTruthy();
});

it("says why it isn't back, and can be left", async () => {
  show("Lantern couldn't bring your story back: You're in the main menu.");
  expect(screen.getByRole("status").textContent).toContain("Your story isn't back yet. Lantern couldn't bring your story back: You're in the main menu.");
  await userEvent.click(screen.getByRole("button", { name: "Not now" }));
  expect(api.leaveStory).toHaveBeenCalledExactlyOnceWith("Lantern");
});
