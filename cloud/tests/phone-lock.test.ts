// @vitest-environment node
// Face ID on the iPhone, and codes that are too old. On this server a minute takes a second.
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { FAST } from "./fast";
import { code, type OnePhone, passkey, phone } from "./phone";
import { given, start, type Started } from "./server";
import { someone } from "./team";

const built = existsSync(fileURLToPath(new URL("../dist/server.js", import.meta.url)));
const LOCKED = { status: 423, said: { locked: true } };
const minutes = (many: number) => new Promise((done) => setTimeout(done, many * 1000));

describe.skipIf(!built)("a locked iPhone", () => {
  let server: Started;
  beforeAll(async () => {
    const its = given();
    server = await start({ ...its, server: its.server + FAST });
    const set = [{ path: "settings.json", stamp: "one", text: '{"apps":[{"exe":"","project":"Town"}],"names":{}}' }];
    await server.dogear("change", { after: 0, set, gone: [] });
  }, 30_000);
  afterAll(() => server.stop());

  async function comesIn(): Promise<OnePhone> {
    const one = phone(server);
    expect((await one.comesIn(await code(someone(server)))).status).toBe(200);
    return one;
  }

  it("opens again with Face ID, and with nothing else", async () => {
    const [mine, open] = [await comesIn(), await comesIn()];
    const key = passkey();
    const { said } = await mine.ask("lock-on");
    expect((await mine.ask("lock-with", key.made("something else"))).status).toBe(409);
    // What it was asked only works once.
    expect((await mine.ask("lock-with", key.made(said.challenge))).said.problem).toContain("too long");
    const again = (await mine.ask("lock-on")).said;
    expect(again.user).not.toBe(said.user);
    expect((await mine.ask("lock-with", key.made(again.challenge))).said).toEqual({ done: true });
    expect((await mine.look()).said.me).toMatchObject({ locks: true });

    await minutes(6);
    expect(await mine.look()).toEqual(LOCKED);
    expect(await mine.does("note", { text: "A", at: "2026-12-24T18:42:10+01:00" })).toEqual(LOCKED);
    expect((await mine.file("Town/a/picture.png")).status).toBe(423);
    expect(await mine.ask("lock-off")).toEqual(LOCKED);
    // One without Face ID just goes on.
    expect((await open.look()).status).toBe(200);

    const unlock = async (signed: (challenge: string) => object) => {
      const { challenge, passkey: name } = (await mine.ask("unlock")).said;
      expect(name).toBe("its-name");
      return (await mine.ask("unlocked", signed(challenge))).status;
    };
    expect(await unlock((it) => passkey().signed(it))).toBe(409);
    expect(await unlock((it) => key.signed(it, false))).toBe(409);
    expect(await unlock(() => key.signed("something older"))).toBe(409);
    expect(await unlock((it) => ({ ...key.signed(it), signature: "MAA" }))).toBe(409);
    expect(await mine.look()).toEqual(LOCKED);
    expect(await unlock((it) => key.signed(it))).toBe(200);
    expect((await mine.look()).status).toBe(200);
    expect((await mine.ask("lock-off")).said).toEqual({ done: true });
  }, 20_000);

  it("can't be let in with a code from a while ago", async () => {
    const shown = await code(someone(server));
    await minutes(6);
    expect((await phone(server).comesIn(shown)).status).toBe(409);
    expect((await phone(server).ask("in", { letters: shown.letters })).status).toBe(409);
  }, 20_000);

  it("has longer once it has scanned the code", async () => {
    const shown = await code(someone(server));
    const asked = { code: new URL(shown.link).hash.slice(1) };
    const mine = phone(server);
    await mine.ask("scanned", asked);
    await minutes(6);
    expect((await mine.ask("in", asked)).status).toBe(200);
  }, 20_000);
});
