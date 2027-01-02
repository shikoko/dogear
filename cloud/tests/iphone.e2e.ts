// From the code on the PC to being taken out, in a browser as big as an iPhone, with the real page and the real server.
import { createServer, type AddressInfo } from "node:net";
import { fileURLToPath } from "node:url";
import { type Browser, expect, type Page, test } from "@playwright/test";
import { type Code, code } from "./phone";
import { given, start, type Started } from "./server";
import { someone } from "./team";

const PICTURE = fileURLToPath(new URL("../../src/phone/icon.png", import.meta.url));
const AT = "2026-12-24T18:42:10+02:00";
const note = (text: string) => JSON.stringify({ text, status: "check", fix: "Moved it", at: AT });
const TEXTS = {
  "settings.json": JSON.stringify({ apps: [{ exe: "", project: "Town" }], names: { Town: "Lantern Town" } }),
  "Town/2026-12-24 184210 the-door/note.json": note("The door is stuck"),
  "Town/2026-12-24 184311 the-lamp/note.json": note("The lamp is out"),
};

let server: Started;
let owner: ReturnType<typeof someone>;
let link: (path?: string) => string;

const freePort = () =>
  new Promise<number>((done) => {
    const taken = createServer().listen(0, "127.0.0.1", () => {
      const { port } = taken.address() as AddressInfo;
      taken.close(() => done(port));
    });
  });

test.beforeEach(async () => {
  const port = await freePort();
  const its = given();
  // A browser takes this computer for a safe address, so it keeps the sign-in and has a passkey for it.
  const address = `http://localhost:${port}`;
  server = await start({ ...its, port, env: { ...its.env, ADDRESS: address } });
  owner = someone(server);
  link = (path = "") => `${address}/phone${path}`;
  await server.dogear("change", { after: 0, set: Object.entries(TEXTS).map(([path, text]) => ({ path, text, stamp: "one" })), gone: [] });
});
test.afterEach(() => server.stop());

/** An iPhone with Face ID. `home` is Dogear on its Home Screen, and the other one is Safari. */
async function iphone(browser: Browser, home: boolean) {
  const context = await browser.newContext();
  const page = await context.newPage();
  const problems: string[] = [];
  page.on("pageerror", (it) => problems.push(String(it)));
  // The browser says when it refuses something that the page isn't allowed (cloud/src/page.ts).
  page.on("console", (it) => it.text().includes("Content Security Policy") && problems.push(it.text()));
  if (home) await page.addInitScript(() => Object.defineProperty(navigator, "standalone", { value: true }));
  const chrome = await context.newCDPSession(page);
  await chrome.send("WebAuthn.enable");
  const options = { protocol: "ctap2", transport: "internal", hasResidentKey: true, hasUserVerification: true, isUserVerified: true } as const;
  const { authenticatorId } = await chrome.send("WebAuthn.addVirtualAuthenticator", { options });
  /** Whose face it sees. */
  const sees = (isMine: boolean) => chrome.send("WebAuthn.setUserVerified", { authenticatorId, isUserVerified: isMine });
  return { page, problems, sees };
}

/** It was in your pocket for six minutes. */
async function away(page: Page) {
  await page.evaluate(() => {
    const now = Date.now;
    const turn = (to: string) => {
      Object.defineProperty(document, "visibilityState", { value: to, configurable: true });
      document.dispatchEvent(new Event("visibilitychange"));
    };
    turn("hidden");
    Date.now = () => now() + 6 * 60_000;
    turn("visible");
  });
}

const comesIn = async (page: Page, shown: Code) => {
  await page.goto(link(new URL(shown.link).hash));
  await page.getByRole("button", { name: "Not now" }).click();
};

test("an iPhone scans the code, and Dogear on its Home Screen gets in", async ({ browser }) => {
  const shown = await code(owner);
  const safari = await iphone(browser, false);
  await safari.page.goto(shown.link);
  await expect(safari.page.getByRole("heading", { name: "Put Dogear on your iPhone" })).toBeVisible();
  expect(await owner.ask("phones")).toMatchObject({ phones: [], waits: { scanned: true } });

  const { page, problems } = await iphone(browser, true);
  await comesIn(page, shown);
  await expect(page.getByRole("button", { name: "Check 2 notes" })).toBeVisible();
  // The address on the Home Screen has the code for good, and it's in without it from now on.
  await page.reload();
  await expect(page.getByRole("button", { name: "Lantern Town" })).toBeVisible();

  // Nobody else gets in with that code, or with its letters.
  const other = await iphone(browser, true);
  await other.page.goto(shown.link);
  await expect(other.page.getByRole("heading", { name: "This Dogear is private" })).toBeVisible();
  await other.page.getByLabel("The letters under the code").fill(shown.letters);
  await other.page.getByRole("button", { name: "Let me in" }).click();
  await expect(other.page.getByRole("alert")).toBeVisible();
  await expect(other.page.getByText("Lantern Town")).toHaveCount(0);
  expect([...problems, ...safari.problems, ...other.problems]).toEqual([]);
});

test("you answer notes and make one with a picture", async ({ browser }) => {
  const { page, problems } = await iphone(browser, true);
  // With the letters, as on an iPhone that has Dogear already.
  await page.goto(link());
  await page.getByLabel("The letters under the code").fill((await code(owner)).letters.toLowerCase());
  await page.getByRole("button", { name: "Let me in" }).click();
  await page.getByRole("button", { name: "Not now" }).click();

  await page.getByRole("button", { name: "Check 2 notes" }).click();
  const first = await page.getByRole("heading", { level: 1 }).textContent();
  await page.getByRole("button", { name: "Fixed" }).click();
  await expect(page.getByText("1 of 1")).toBeVisible();
  await expect(page.getByRole("heading", { level: 1 })).not.toHaveText(first ?? "");
  await page.getByRole("button", { name: "Still wrong" }).click();
  await page.getByRole("textbox").fill("Now it's too bright");
  await page.getByRole("button", { name: "Send back to Claude" }).click();
  await expect(page.getByRole("heading", { name: "Notes" })).toBeVisible();

  await page.getByRole("button", { name: "New note" }).click();
  await page.getByRole("textbox").fill("The cat is blue");
  await page.locator("input[type=file]").setInputFiles(PICTURE);
  await expect(page.getByAltText("The one you chose")).toBeVisible();
  await page.getByRole("button", { name: "Save" }).click();
  await page.getByRole("button", { name: /The cat is blue/ }).click();
  const picture = page.locator(".one-note img").first();
  await expect.poll(() => picture.evaluate((it: HTMLImageElement) => it.naturalWidth)).toBeGreaterThan(0);

  // Dogear on the PC hears all of it.
  const { done } = await server.dogear<{ done: { done: { what: string } }[] }>("news");
  expect(JSON.stringify(done)).toContain("Now it's too bright");
  expect(JSON.stringify(done)).toContain("The cat is blue");
  expect(problems).toEqual([]);
});

test("Face ID keeps others out, and the PC takes the iPhone out", async ({ browser }) => {
  const { page, problems, sees } = await iphone(browser, true);
  await page.goto(link(new URL((await code(owner)).link).hash));
  await page.getByRole("button", { name: "Turn on Face ID" }).click();
  await expect(page.getByRole("button", { name: "Check 2 notes" })).toBeVisible();

  await away(page);
  await expect(page.getByRole("heading", { name: "Dogear is locked" })).toBeVisible();
  await expect(page.getByText("The door is stuck")).toHaveCount(0);
  await sees(false);
  await page.getByRole("button", { name: "Unlock with Face ID" }).click();
  await expect(page.getByRole("alert")).toBeVisible();
  await sees(true);
  await page.getByRole("button", { name: "Unlock with Face ID" }).click();
  await expect(page.getByRole("button", { name: "Check 2 notes" })).toBeVisible();

  const { phones } = await owner.ask<{ phones: { number: number; locks: boolean }[] }>("phones");
  expect(phones).toMatchObject([{ locks: true }]);
  await owner.ask("phone-out", { phone: phones[0].number });
  await page.reload();
  await expect(page.getByRole("heading", { name: "This iPhone was taken out" })).toBeVisible();
  await expect(page.getByText("The door is stuck")).toHaveCount(0);
  expect(problems).toEqual([]);
});
