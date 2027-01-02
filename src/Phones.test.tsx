import { act, cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { People, SharedProject } from "./peopleApi";
import { Phones, placesOf } from "./Phones";
import type { PhoneIn } from "./phonesApi";
import { usePhones } from "./usePhones";

const api = vi.hoisted(() => ({ phones: vi.fn(), phoneCode: vi.fn(), hidePhoneCode: vi.fn(), removePhone: vi.fn() }));
vi.mock("./phonesApi", () => api);

const phone = (number: number, rest: Partial<PhoneIn> = {}): PhoneIn => ({ number, person: { number: 1, name: "Bogdan" }, made: Date.UTC(2026, 11, 24, 12), last: Date.now() - 5 * 60_000, locks: true, sees: null, ...rest });
const shared = (at: string, by: string): SharedProject => ({ project: `${by}'s`, mine: at === "", at, me: 2, people: [{ number: 1, name: by, was: [] }], members: [], invited: [], waiting: 0, left: 0, offline: false, problem: "" });
const people = (canShare: boolean, ...projects: SharedProject[]): People => ({ called: "", canShare, projects, out: [] });
const CODE = { rows: ["#.#", ".#.", "#.#"], letters: "K7QF-2MXD", until: Date.now() + 300_000 };
const press = (name: string) => userEvent.click(screen.getByRole("button", { name }));
const onSetUp = vi.fn();
let waits: { until: number; scanned: boolean } | null = null;
let there: PhoneIn[] = [];

function Page({ now }: { now: People }) {
  const places = placesOf(now);
  const at = places[0]?.at ?? null;
  return <Phones {...usePhones(at)} places={places} at={at} onPlace={vi.fn()} onSetUp={onSetUp} />;
}

beforeEach(() => {
  [waits, there] = [null, []];
  for (const command of Object.values(api)) command.mockReset().mockResolvedValue(undefined);
  api.phones.mockImplementation(async () => ({ phones: there, waits }));
  api.phoneCode.mockImplementation(async () => {
    waits = { until: CODE.until, scanned: false };
    return CODE;
  });
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

it("shows the code until an iPhone is in", async () => {
  render(<Page now={people(true)} />);
  await press("Show the code");
  expect(await screen.findByRole("img", { name: "The code to scan" })).toBeTruthy();
  expect(screen.getByText("K7QF-2MXD")).toBeTruthy();
  expect(api.phoneCode).toHaveBeenCalledWith("");
  vi.useFakeTimers();
  cleanup();
  render(<Page now={people(true)} />);
  await act(async () => screen.getByRole("button", { name: "Show the code" }).click());
  waits = { until: CODE.until, scanned: true };
  await act(() => vi.advanceTimersByTimeAsync(3000));
  expect(screen.getByRole("status").textContent).toBe("It was scanned. Open Dogear from the iPhone's Home Screen now.");
  [waits, there] = [null, [phone(1)]];
  await act(() => vi.advanceTimersByTimeAsync(3000));
  expect(screen.queryByRole("img", { name: "The code to scan" })).toBeNull();
  expect(screen.getByText("1 iPhone is in")).toBeTruthy();
});

it("hides the code, which doesn't work any more then", async () => {
  render(<Page now={people(true)} />);
  await press("Show the code");
  waits = null;
  await press("Hide it");
  expect(api.hidePhoneCode).toHaveBeenCalledWith("");
  expect(screen.queryByText("K7QF-2MXD")).toBeNull();
});

it("takes an iPhone out, after asking", async () => {
  there = [phone(1), phone(2, { person: { number: 2, name: "Ana" }, locks: false, sees: ["Lantern Town", "Diary"] })];
  render(<Page now={people(true)} />);
  const [, hers] = await screen.findAllByRole("listitem");
  expect(hers.textContent).toContain("Opens without Face ID. Sees only Lantern Town and Diary.");
  await userEvent.click(within(hers).getByRole("button", { name: "Remove" }));
  expect(api.removePhone).not.toHaveBeenCalled();
  there = there.slice(0, 1);
  await press("Remove it");
  expect(api.removePhone).toHaveBeenCalledWith("", 2);
  expect(await screen.findByText("1 iPhone is in")).toBeTruthy();
});

it("says since when each one is in, if somebody has two", async () => {
  there = [phone(1), phone(2), phone(3, { person: { number: 1, name: "" } })].slice(0, 2);
  render(<Page now={people(true)} />);
  const all = await screen.findAllByRole("listitem");
  expect(all.map((it) => /since .*24/.test(it.textContent ?? ""))).toEqual([true, true]);
});

it("says what's wrong, and asks again", async () => {
  api.phoneCode.mockRejectedValue("Cloudflare can't be reached right now.");
  render(<Page now={people(true)} />);
  await press("Show the code");
  expect((await screen.findByRole("alert")).textContent).toBe("Cloudflare can't be reached right now.");
});

it("needs a cloud copy, or someone who shares theirs", async () => {
  render(<Page now={people(false)} />);
  expect(api.phones).not.toHaveBeenCalled();
  await press("Set up the cloud copy");
  expect(onSetUp).toHaveBeenCalled();
  cleanup();
  render(<Page now={people(false, shared("https://dogear.ana.workers.dev", "Ana"))} />);
  await press("Show the code");
  expect(api.phoneCode).toHaveBeenCalledWith("https://dogear.ana.workers.dev");
  expect(placesOf(people(true, shared("", "Me"), shared("https://a", "Ana"), shared("https://a", "Ana"))).map((it) => it.name)).toEqual(["Your projects", "Ana's projects"]);
});
