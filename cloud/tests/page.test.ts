// @vitest-environment node
// The page that an iPhone opens, as the server sends it.
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { start, type Started } from "./server";

const built = existsSync(fileURLToPath(new URL("../dist/server.js", import.meta.url)));

describe.skipIf(!built)("the page for an iPhone", () => {
  let server: Started;
  beforeAll(async () => void (server = await start()), 30_000);
  afterAll(() => server.stop());

  it("says nothing of anyone, and only takes what's from here", async () => {
    const page = await server.ask("/phone");
    expect(page.status).toBe(200);
    expect(page.headers.get("Content-Type")).toBe("text/html; charset=utf-8");
    expect(page.headers.get("Cache-Control")).toBe("no-cache");
    expect(page.headers.get("Set-Cookie")).toBeNull();
    const safe = page.headers.get("Content-Security-Policy") ?? "";
    for (const its of ["default-src 'none'", "script-src 'self'", "connect-src 'self'", "frame-ancestors 'none'"]) expect(safe.split("; ")).toContain(its);
    const html = await page.text();
    expect(html).toContain('<div id="root"></div>');
    // Everything it names is from this server, and none of it is in the page itself.
    for (const [, from] of html.matchAll(/(?:src|href)="([^"]+)"/g)) expect(from).toMatch(/^\/phone\/a\/[\w-]+\.\w+$/);
    expect(html).not.toMatch(/<script[^>]*>[^<]|<style|style=/);
  });

  it("sends its parts, which never change under the same name", async () => {
    const html = await (await server.ask("/phone")).text();
    const named = [...html.matchAll(/"(\/phone\/a\/[^"]+)"/g)].map(([, from]) => from);
    expect(named.map((from) => from.split(".").at(-1)).sort()).toEqual(["css", "js", "png"]);
    const types = { css: "text/css; charset=utf-8", js: "text/javascript; charset=utf-8", png: "image/png" };
    for (const from of named) {
      const part = await server.ask(from);
      expect(part.status).toBe(200);
      expect(part.headers.get("Content-Type")).toBe(types[from.split(".").at(-1) as keyof typeof types]);
      expect(part.headers.get("Cache-Control")).toBe("public, max-age=31536000, immutable");
    }
    // A page that's still open hears which one is the newest.
    const answer = await server.ask("/phone/look", { method: "POST", headers: { Origin: "https://dogear.example.workers.dev" }, body: "{}" });
    expect(answer.headers.get("Dogear-Page")).toBe(named.find((from) => from.endsWith(".js"))?.split("/").at(-1));
  });

  it("has nothing else there", async () => {
    for (const from of ["/phone/a/other.js", "/phone/a/", "/phone/index.html", "/phone/", "/phone/file/Town/note.json"]) {
      const answer = await server.ask(from);
      expect([401, 404]).toContain(answer.status);
    }
  });
});
