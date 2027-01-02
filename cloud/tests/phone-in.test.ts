// @vitest-environment node
// Who gets in with an iPhone, and who doesn't.
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { code, phone } from "./phone";
import { letIn, start, type Started } from "./server";
import { join, SECRETS, someone } from "./team";

const built = existsSync(fileURLToPath(new URL("../dist/server.js", import.meta.url)));
const NOTE = JSON.stringify({ text: "The door is stuck", status: "check", fix: "Moved it" });
const PAGE = "# Oil\nPage: oil\nKind: Things\n\nYou press it.\n";
const OUT = { status: 401, said: { out: true } };

describe.skipIf(!built)("letting an iPhone in", () => {
  let server: Started;
  let owner: ReturnType<typeof someone>;
  beforeEach(async () => {
    server = await start();
    owner = someone(server);
    const about = { apps: ["Town", "Diary"].map((project) => ({ exe: "", project })), names: { Town: "Lantern Town" } };
    const texts = {
      "settings.json": JSON.stringify(about),
      "Town/2026-12-24 184210 the-door/note.json": NOTE,
      "Town/pc.json": '{"folder":"C:\\\\secret"}',
      "Town/pages/oil.md": PAGE,
      "Town/pages/.seen.json": "{}",
      "Diary/2026-12-24 184210 mine/note.json": NOTE,
    };
    const set = Object.entries(texts).map(([path, text]) => ({ path, text, stamp: "one" }));
    await server.dogear("change", { after: 0, set, gone: [] });
  }, 30_000);
  afterEach(() => server.stop());

  it("only takes one that shows a code from the PC, and that once", async () => {
    const mine = phone(server);
    expect(await mine.look()).toEqual(OUT);
    const shown = await code(owner);
    expect(shown.link).toMatch(/^https:\/\/dogear\.example\.workers\.dev\/phone#[0-9a-f]{32}$/);
    expect(shown.letters).toMatch(/^[A-HJ-NP-Z2-9]{4}-[A-HJ-NP-Z2-9]{4}$/);
    expect(await mine.comesIn(shown)).toEqual({ status: 200, said: { done: true } });
    // No page can read it, no other website can use it, and it's only ever sent here.
    expect(mine.its.set).toMatch(/^__Host-dogear=[0-9a-f]{64}; Path=\/; Max-Age=34560000; Secure; HttpOnly; SameSite=Strict$/);
    expect((await mine.look()).said.projects).toEqual([{ project: "Diary", name: "Diary" }, { project: "Town", name: "Lantern Town" }]);
    const other = phone(server);
    expect((await other.comesIn(shown)).said.problem).toContain("doesn't work any more");
    expect(await other.look()).toEqual(OUT);
  });

  it("takes the letters too, but nobody can guess them", async () => {
    const shown = await code(owner);
    const mine = phone(server);
    expect((await mine.ask("in", { letters: "AAAA-AAAA" })).status).toBe(409);
    expect((await mine.ask("in", { letters: ` ${shown.letters.toLowerCase().replace("-", " ")}` })).status).toBe(200);
    const next = await code(owner);
    const guesses = Array.from({ length: 10 }, (_, at) => phone(server).ask("in", { letters: `AAAA-AAA${at}` }));
    expect((await Promise.all(guesses)).every(({ status }) => status === 409)).toBe(true);
    // Now not even the right ones work, and the code to scan still does.
    expect((await phone(server).ask("in", { letters: next.letters })).status).toBe(409);
    expect((await phone(server).comesIn(next)).status).toBe(200);
  });

  it("knows nobody who makes up a key, or who isn't Dogear's own page", async () => {
    const mine = phone(server);
    await mine.comesIn(await code(owner));
    expect(await phone(server, `__Host-dogear=${"0".repeat(64)}`).look()).toMatchObject({ status: 401 });
    expect(await phone(server, "__Host-dogear=1").look()).toEqual(OUT);
    expect((await mine.ask("look", {}, { Origin: "https://somewhere.example" })).status).toBe(403);
    expect((await mine.ask("nothing")).status).toBe(404);
    expect((await server.ask("/phone/look", { headers: { Cookie: mine.its.cookie } })).status).toBe(405);
    // What's kept isn't what the phone shows.
    const kept = mine.its.cookie.split("=")[1];
    expect(JSON.stringify(await owner.ask("phones"))).not.toContain(kept);
  });

  it("shows the phones on the PC, and one that's taken out is out at once", async () => {
    const [mine, lost] = [phone(server), phone(server)];
    await mine.comesIn(await code(owner));
    await lost.comesIn(await code(owner));
    const { phones, waits } = await owner.ask<{ phones: { number: number }[]; waits: unknown }>("phones");
    expect(phones).toMatchObject([{ number: 1, person: { number: 1 }, locks: false, sees: null }, { number: 2 }]);
    expect(waits).toBeNull();
    expect(await owner.ask("phone-out", { phone: 2 })).toEqual({ done: true });
    expect(await lost.look()).toEqual(OUT);
    expect(lost.its.cookie).toBe("");
    expect((await mine.look()).status).toBe(200);
    // And the phone can take itself out.
    expect((await mine.ask("out")).status).toBe(200);
    expect(await owner.ask("phones")).toMatchObject({ phones: [] });
  });

  it("says whether the code was scanned, and hides it", async () => {
    const shown = await code(owner);
    expect(await owner.ask("phones")).toMatchObject({ waits: { until: shown.until, scanned: false } });
    await phone(server).ask("scanned", { code: new URL(shown.link).hash.slice(1) });
    const { waits } = await owner.ask<{ waits: { until: number } }>("phones");
    expect(waits).toMatchObject({ scanned: true });
    expect(waits.until).toBeGreaterThan(shown.until);
    await owner.ask("phone-hide");
    expect((await phone(server).comesIn(shown)).status).toBe(409);
  });

  it("takes the place of the same phone if it comes in again", async () => {
    const mine = phone(server);
    await mine.comesIn(await code(owner));
    await mine.comesIn(await code(owner));
    expect(await owner.ask("phones")).toMatchObject({ phones: [{ number: 2 }] });
  });

  it("only shows someone who's invited what they're invited to", async () => {
    await owner.ask("share", { project: "Town", name: "Lantern Town", as: "Bogdan" });
    expect(await someone(server, SECRETS.ana).ask("phone-code")).toMatchObject({ problem: expect.stringContaining("isn't in a project") });
    const ana = await join(server, "Ana", SECRETS.ana);
    const hers = phone(server);
    await hers.comesIn(await code(ana));
    const { said } = await hers.look({ project: "Diary" });
    expect(said).toMatchObject({ me: { number: 2, name: "Ana" }, projects: [{ project: "Town", name: "Lantern Town" }], project: "Town" });
    expect(said.seen.notes).toMatchObject([{ project: "Town", note: { text: "The door is stuck" } }]);
    // What the owner has read isn't hers to know.
    expect(said.seen.pages).toMatchObject([{ title: "Oil", isNew: false }]);
    expect((await hers.does("fixed", { project: "Diary", id: "2026-12-24 184210 mine", fix: "Moved it" })).said.problem).toContain("can't see");
    for (const path of ["Diary/2026-12-24 184210 mine/note.json", "Town/pc.json", "Town/../Diary/a.png"]) {
      expect([404, 409]).toContain((await hers.file(path)).status);
    }

    const mine = phone(server);
    await mine.comesIn(await code(owner));
    expect((await mine.look({ project: "Town" })).said.seen.pages).toMatchObject([{ isNew: true }]);
    // She sees her own phone, and the owner sees both.
    const [herPhones, all] = [await ana.ask<{ phones: unknown[] }>("phones"), await owner.ask<{ phones: unknown[] }>("phones")];
    expect(herPhones.phones).toMatchObject([{ number: 1, person: { name: "Ana" }, sees: ["Lantern Town"] }]);
    expect(all.phones).toHaveLength(2);
    await ana.ask("phone-out", { phone: 2 });
    expect((await mine.look()).status).toBe(200);
    // Out of the project on the PC is out of it on the phone.
    await owner.ask("remove", { project: "Town", person: 2 });
    expect((await hers.look()).said).toMatchObject({ projects: [], project: "", seen: null });
    await owner.ask("phone-out", { phone: 1 });
    expect(await hers.look()).toEqual(OUT);
  });

  it("gives an AI nothing of the phones", async () => {
    await phone(server).comesIn(await code(owner));
    const ai = await letIn(server);
    expect((await ai.call("list_notes", {})).text).toContain("2 waiting for the person to check");
    // Its key opens nothing of them either.
    expect(await phone(server).ask("look", {}, { Authorization: `Bearer ${ai.token}` })).toEqual(OUT);
  });
});
