// @vitest-environment node
// The page that an invitation opens in a browser.
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { start, type Started } from "./server";
import { SECRETS, someone } from "./team";

const built = existsSync(fileURLToPath(new URL("../dist/server.js", import.meta.url)));

describe.skipIf(!built)("the page of an invitation", () => {
  let server: Started;
  let owner: ReturnType<typeof someone>;
  beforeEach(async () => {
    server = await start();
    owner = someone(server);
    await owner.ask("share", { project: "Town", name: "Lantern <b>Town</b>", as: "Bogdan & co" });
  }, 30_000);
  afterEach(() => server.stop());

  async function open(code: string) {
    const page = await server.ask(`/join/${code}`);
    return { status: page.status, headers: page.headers, html: await page.text() };
  }

  it("says who invites you, and opens Dogear", async () => {
    const { code } = await owner.ask<{ code: string }>("invite", { project: "Town" });
    const { status, headers, html } = await open(code);
    expect(status).toBe(200);
    expect(html).toContain('<span class="person">Bogdan &#38; co</span> invites you to test Lantern &#60;b&#62;Town');
    expect(html).toContain(`href="dogear://join/dogear.example.workers.dev/${code}"`);
    // It needs nothing from anywhere else, and doesn't say where you came from.
    expect(headers.get("Content-Security-Policy")).toContain("default-src 'none'");
    expect(headers.get("Referrer-Policy")).toBe("no-referrer");
    expect([...html.matchAll(/url\((?!["']?data:)/g)]).toEqual([]);
    // Looking at it doesn't use it up.
    await open(code);
    expect(await someone(server, SECRETS.ana).ask("join", { code, name: "Ana" })).toMatchObject({ me: 2 });
    expect(await open(code)).toMatchObject({ status: 404, html: expect.stringContaining("work any more") });
  });

  it("gives Dogear the newest note's picture for its own page", async () => {
    const { code } = await owner.ask<{ code: string }>("invite", { project: "Town" });
    const picture = (who = someone(server, SECRETS.ana)) => who.ask<string | null>("picture", { code });
    expect(await picture()).toBeNull();
    for (const [day, words] of [["2026-12-20", "older"], ["2026-12-28", "newer"]]) {
      const bytes = new TextEncoder().encode(words);
      const [room] = (await owner.ask<{ key: string; link: string }[]>("room", { project: "Town", sizes: [bytes.length] }))!;
      await fetch(room.link, { method: "PUT", body: bytes });
      const note = `Town/${day} 100000 the-door`;
      await owner.change([
        { path: `${note}/screenshot.png`, was: 0, key: room.key },
        { path: `${note}/note.json`, was: 0, text: JSON.stringify({ text: words, picture: "screenshot.png" }) },
      ]);
    }
    // A note without one is passed over.
    await owner.change([{ path: "Town/2026-12-29 100000 the-lamp/note.json", was: 0, text: JSON.stringify({ text: "No picture" }) }]);
    expect(await (await fetch((await picture())!)).text()).toBe("newer");
    expect(await someone(server, SECRETS.ana).ask("picture", { code: "0".repeat(32) })).toHaveProperty("problem");
  });

  it("says so when an invitation doesn't work", async () => {
    const { code, id } = await owner.ask<{ code: string; id: number }>("invite", { project: "Town" });
    await owner.ask("take-back", { project: "Town", id });
    for (const none of [code, "0".repeat(32)]) {
      const { status, html } = await open(none);
      expect(status).toBe(404);
      expect(html).not.toContain("dogear://");
    }
    expect((await server.ask("/join/<script>")).status).toBe(404);
  });
});
