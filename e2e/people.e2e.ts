import { expect, type Page, test } from "@playwright/test";
import type { Listed } from "../src/api";
import type { Invitation, People, SharedProject } from "../src/peopleApi";
import { CLOUD, NOTES, OVERVIEW, PLAN } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const overview = { ...OVERVIEW, settings: { ...OVERVIEW.settings, names: { Lantern: "Lantern Town" } } };
const DAY = 24 * 60 * 60_000;
const minutesAgo = (minutes: number) => Date.now() - minutes * 60_000;
const pc = (behind: number, version: string) => ({ version, branch: "feature/big-build", commit: "abc", behind });

const TOWN: SharedProject = {
  project: "Lantern",
  mine: true,
  at: "",
  me: 1,
  people: ["Bogdan", "Ana", "Tom"].map((name, at) => ({ number: at + 1, name, was: [] })),
  members: [
    { person: 1, git: true, last: minutesAgo(0), pc: pc(0, "0.4.12") },
    { person: 2, git: false, last: minutesAgo(3), pc: pc(3, "0.4.11") },
    { person: 3, git: false, last: minutesAgo(400_000), pc: null },
  ],
  invited: [{ id: 7, until: Date.now() + 6 * DAY }],
  waiting: 0,
  left: 0,
  offline: false,
  problem: "",
};
const ALONE: People = { called: "", canShare: true, projects: [], out: [] };
const TOGETHER: People = { called: "Bogdan", canShare: true, projects: [TOWN], out: [] };
const INVITED: Invitation = {
  about: { by: "Bogdan", project: "Town", name: "Lantern Town", plans: 12, notes: 4, films: 1 },
  picture: "",
  problem: "",
  here: null,
};

async function open(page: Page, people: People, others: Record<string, unknown> = {}) {
  const notes: Listed[] = structuredClone(NOTES);
  await openPage(page, {
    label: "notebook",
    overview,
    notes,
    plans: [PLAN],
    others: { people, cloud_copy: CLOUD, open_apps: [], ...others },
  });
}

/** Goes to the People page of Lantern Town. */
async function openPeople(page: Page, people: People, others: Record<string, unknown> = {}) {
  await open(page, people, others);
  await page.getByRole("button", { name: "All projects" }).click();
  await page.locator(".project-switch .menu").getByRole("button", { name: /^Lantern Town/ }).click();
  await page.getByRole("navigation").getByRole("button", { name: /^People/ }).click();
}

const last = async (page: Page, command: string) => (await sent(page)).filter(([it]) => it === command).at(-1)?.[1];

test("the first invitation says who you are, and copies a link", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await openPeople(page, ALONE, { invite: "https://dogear.example.workers.dev/join/abc" });
  await expect(page.getByRole("heading", { name: "People in Lantern Town" })).toBeVisible();
  const copy = page.getByRole("button", { name: "Copy the invitation" });
  await expect(copy).toBeDisabled();
  await page.getByLabel("Your name").fill("Bogdan");
  await expect(page.locator(".person")).toHaveText("Bogdan");
  expect(await cutOff(page)).toEqual([]);
  await copy.click();
  await expect.poll(() => last(page, "invite")).toEqual({ project: "Lantern", called: "Bogdan" });
  expect(await page.evaluate(() => navigator.clipboard.readText())).toContain("/join/abc");
});

test("without a cloud copy, that comes first", async ({ page }) => {
  await openPeople(page, { ...ALONE, canShare: false });
  await expect(page.getByRole("button", { name: "Copy the invitation" })).toBeDisabled();
  await page.getByRole("button", { name: "Set it up" }).click();
  await expect(page.getByRole("heading", { name: "Cloud copy" })).toBeVisible();
  await page.getByRole("button", { name: "Back" }).click();
  await expect(page.getByRole("heading", { name: "People in Lantern Town" })).toBeVisible();
});

test("everyone in a project is on its page", async ({ page }) => {
  await openPeople(page, TOGETHER);
  await expect(page.getByRole("navigation").getByRole("button", { name: "People 3" })).toHaveAttribute("aria-pressed", "true");
  const row = (name: string) => page.locator(".people li").filter({ has: page.locator(".person", { hasText: name }) });
  await expect(row("Bogdan")).toContainText("You, on this PC");
  await expect(row("Bogdan").getByRole("button")).toHaveCount(0);
  await expect(row("Ana")).toContainText("Here 3 minutes ago");
  await expect(row("Ana").locator(".behind")).toHaveText("3 commits behind on feature/big-build, last ran 0.4.11");
  await expect(page.locator(".waits")).toContainText("Waiting for them to open the link");
  expect(await cutOff(page)).toEqual([]);

  await row("Ana").getByRole("checkbox").click();
  await expect.poll(() => last(page, "does_git")).toEqual({ project: "Lantern", person: 2, does: true });
  // It asks first.
  await row("Ana").getByRole("button", { name: "Remove" }).click();
  await expect(row("Ana")).toContainText("Take Ana out of this project?");
  expect(await last(page, "remove_person")).toBeUndefined();
  await row("Ana").getByRole("button", { name: "Remove Ana" }).click();
  await expect.poll(() => last(page, "remove_person")).toEqual({ project: "Lantern", person: 2 });
  await page.getByRole("button", { name: "Take it back" }).click();
  await expect.poll(() => last(page, "take_back")).toEqual({ project: "Lantern", invited: 7 });
  await page.getByRole("button", { name: "Stop sharing" }).click();
  await page.getByRole("button", { name: "Keep sharing" }).click();
  await page.getByRole("button", { name: "Stop sharing" }).click();
  await page.getByRole("button", { name: "Stop sharing it" }).click();
  await expect.poll(() => last(page, "stop_sharing")).toEqual({ project: "Lantern" });
});

test("someone who joined can only leave", async ({ page }) => {
  await openPeople(page, { ...TOGETHER, projects: [{ ...TOWN, mine: false, at: "https://b", me: 2, invited: [], offline: true }] });
  await expect(page.getByRole("checkbox")).toHaveCount(0);
  await expect(page.getByText("can't be reached right now")).toBeVisible();
  await page.getByRole("button", { name: "Leave Lantern Town" }).click();
  await expect(page.getByText("goes to the Recycle Bin")).toBeVisible();
  await page.getByRole("button", { name: "Leave", exact: true }).click();
  await expect.poll(() => last(page, "leave_project")).toEqual({ project: "Lantern" });
});

test("the settings have everyone, and your own name", async ({ page }) => {
  await open(page, TOGETHER);
  await page.getByRole("button", { name: "Settings" }).click();
  await page.getByRole("navigation").getByRole("button", { name: "People 2" }).click();
  await expect(page.locator(".roster .person")).toHaveText(["Ana", "Tom"]);
  await expect(page.locator(".roster li").first()).toContainText("Lantern Town");
  expect(await cutOff(page)).toEqual([]);
  await page.getByLabel("Your name").fill("Bogdan R");
  await page.keyboard.press("Enter");
  await expect.poll(() => last(page, "call_me")).toEqual({ name: "Bogdan R" });
  await page.locator(".roster li").first().getByRole("button", { name: "Remove" }).click();
  await page.getByRole("button", { name: "Remove Ana" }).click();
  await expect.poll(() => last(page, "remove_person")).toEqual({ project: "Lantern", person: 2 });
});

test("an invitation says what it's for, and joins once you say so", async ({ page }) => {
  await open(page, ALONE, { invitation: INVITED, join_project: "Lantern", open_apps: [{ exe: "town.exe", title: "Lantern Town 0.4" }] });
  await expect(page.getByRole("heading", { name: "Bogdan invites you to test Lantern Town" })).toBeVisible();
  // The one on the list has the project's name.
  await expect(page.getByLabel("Your app")).toHaveValue("lantern.exe");
  await expect(page.getByRole("button", { name: "Join" })).toBeDisabled();
  expect(await cutOff(page)).toEqual([]);
  await page.getByLabel("Your app").selectOption("town.exe");
  await page.getByLabel("Your name").fill("Ana");
  await page.keyboard.press("Enter");
  await expect.poll(() => last(page, "join_project")).toEqual({ name: "Ana", exe: "town.exe" });
  await expect(page.getByRole("heading", { name: "You're in" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Lantern Town", exact: true })).toBeVisible();
  expect(await cutOff(page)).toEqual([]);
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { name: "You're in" })).toHaveCount(0);
  await expect(page.getByRole("navigation").getByRole("button", { name: "Home" })).toHaveAttribute("aria-pressed", "true");
});

test("an invitation shows first in a Dogear with nothing in it, and over the settings", async ({ page }) => {
  await openPage(page, {
    label: "notebook",
    overview: { ...OVERVIEW, settings: { ...OVERVIEW.settings, apps: [], names: {} } },
    notes: [],
    others: { people: ALONE, invitation: INVITED, open_apps: [{ exe: "town.exe", title: "Lantern Town 0.4" }] },
  });
  await expect(page.getByRole("heading", { name: /invites you/ })).toBeVisible();
  await expect(page.getByLabel("Your app")).toHaveValue("town.exe");
  await page.getByRole("button", { name: "Not now" }).click();
  await expect(page.getByRole("button", { name: "Add an open app" })).toBeVisible();
});

test("going on to something else puts an invitation away", async ({ page }) => {
  await open(page, ALONE, { invitation: INVITED });
  await page.getByRole("navigation").getByRole("button", { name: "Statistics" }).click();
  await expect(page.getByRole("heading", { name: /invites you/ })).toHaveCount(0);
  expect((await sent(page)).filter(([it]) => it === "not_now")).toHaveLength(1);
});

test("an invitation that doesn't work is put away", async ({ page }) => {
  await open(page, ALONE, { invitation: { ...INVITED, about: null, problem: "This invitation doesn't work any more. Ask for a new one." } });
  await expect(page.getByText("Ask for a new one.")).toBeVisible();
  await page.getByRole("button", { name: "OK" }).click();
  await expect.poll(async () => (await sent(page)).some(([it]) => it === "not_now")).toBe(true);
});

test("you hear that a project is gone", async ({ page }) => {
  await open(page, { ...ALONE, out: ["Paintbox"] });
  await expect(page.getByRole("status").filter({ hasText: "You aren't in Paintbox any more." })).toBeVisible();
  await page.getByRole("button", { name: "OK" }).click();
  await expect.poll(async () => (await sent(page)).some(([it]) => it === "seen_out")).toBe(true);
});
