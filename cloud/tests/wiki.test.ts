// @vitest-environment node
// Pages of a wiki that an AI in the cloud sends, with the pictures they show.
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { letIn, start, type Started } from "./server";

const built = existsSync(fileURLToPath(new URL("../dist/server.js", import.meta.url)));
const PNG = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==", "base64");
const page = (name: string, more = "") => `# The ${name}\nPage: ${name}\nKind: Places\n${more}`;

interface News {
  done: { number: number; did: { did: string } }[];
}

describe.skipIf(!built)("the wiki in the cloud copy", () => {
  let server: Started;
  let ai: Awaited<ReturnType<typeof letIn>>;
  beforeAll(async () => {
    server = await start();
    ai = await letIn(server);
    const text = JSON.stringify({ apps: [{ exe: "", project: "Town" }], names: {} });
    await server.dogear("change", { after: 0, set: [{ path: "settings.json", stamp: "one", text }], gone: [] });
  }, 30_000);
  afterAll(() => server.stop());

  async function promised() {
    const { text } = await ai.call("send_files", { files: [{ name: "well.png", size: PNG.length }] });
    const [, name = "", link = ""] = /as `([^`]+)`: .* "([^"]+)"/.exec(text) ?? [];
    return { name, put: () => fetch(link, { method: "PUT", body: new Uint8Array(PNG) }) };
  }

  it("saves the pages that are right, and says what's wrong in the others", async () => {
    const pages = [page("well"), "# A page\nPage: mill\nKind: Places\n## Quick actions\n- Go\nDo: go mill\n"];
    const { worked, text } = await ai.call("send_pages", { project: "Town", pages });
    expect(worked).toBe(true);
    expect(text).toContain("`well`");
    expect(text).toMatch(/`mill`[^]*line 6/i);
    expect(await server.dogear("have")).toHaveProperty("Town/pages/well.md");
    expect(await server.dogear("have")).not.toHaveProperty("Town/pages/mill.md");
  });

  it("wants a page's picture to be there first", async () => {
    const { name, put } = await promised();
    const send = () => ai.call("send_pages", { project: "Town", pages: [page("bakery", `Picture: ${name}: By day\n`)] });
    expect((await send()).text).not.toContain("New: `bakery`");
    expect((await put()).status).toBe(200);
    expect((await send()).text).toContain("New: `bakery`");
    // Dogear on the PC can have it.
    const there = await server.dogear<{ link: string }>("sent", { name });
    expect(Buffer.from(await (await fetch(there.link)).arrayBuffer())).toEqual(PNG);
    // The page can be sent again with the picture it has.
    expect((await send()).text).not.toContain("line");
  });

  it("changes, lists and takes out a page", async () => {
    const changed = await ai.call("change_page", { project: "Town", page: "well", changed: "It's dry", sections: [{ action: "add", heading: "Leads to", text: "- [[ana]]" }] });
    expect(changed.worked).toBe(true);
    const read = await ai.call("read_page", { project: "Town", page: "well" });
    expect(read.text).toContain("Changed: It's dry");
    const list = (await ai.call("list_pages", { project: "Town" })).text;
    expect(list).toContain("`ana`");
    expect(list).toContain("`bakery`");
    await ai.call("remove_page", { project: "Town", page: "well" });
    const { done } = await server.dogear<News>("news");
    expect(done.map(({ did }) => did.did)).toEqual(["page", "page", "page", "page_changed", "page_removed"]);
  });
});
