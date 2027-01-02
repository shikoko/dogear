// @vitest-environment node
// Test cases that an AI in the cloud sends, labels and marks. Dogear on the PC does the same after that.
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { letIn, start, type Started } from "./server";

const built = existsSync(fileURLToPath(new URL("../dist/server.js", import.meta.url)));
const bakery = "# The bakery\nPage: bakery\nKind: Places\n";
const loaf = (more = "") => `# Buy a loaf\nCase: buy-a-loaf\nType: Quest\nPart: Shops\n${more}\n- Buy one [id: buy]\n  Check: \`bag count bread\`: 1\n`;

interface News {
  done: { number: number; did: { did: string } }[];
}

describe.skipIf(!built)("test cases in the cloud copy", () => {
  let server: Started;
  let ai: Awaited<ReturnType<typeof letIn>>;
  const send = (text: string) => ai.call("send_cases", { project: "Town", cases: [{ text }], new_types: ["Quest"], new_parts: ["Shops"] });
  beforeAll(async () => {
    server = await start();
    ai = await letIn(server);
    const text = JSON.stringify({ apps: [{ exe: "", project: "Town" }], names: {} });
    await server.dogear("change", { after: 0, set: [{ path: "settings.json", stamp: "one", text }], gone: [] });
  }, 30_000);
  afterAll(() => server.stop());

  it("saves one, and says what's wrong with another", async () => {
    expect((await send(loaf())).worked).toBe(true);
    expect(await server.dogear("have")).toHaveProperty("Town/cases/buy-a-loaf.md");
    const { worked, text } = await send("# Light the lamp\nCase: lamp\nType: Quest\nPart: Shops\n\n- Stop: Tell me\n");
    expect(worked).toBe(false);
    expect(text).toMatch(/`lamp`[^]*Stop: Tell me[^]*no stops/i);
    expect(await server.dogear("have")).not.toHaveProperty("Town/cases/lamp.md");
  });

  it("names a page's test cases once the page says that something changed", async () => {
    await ai.call("send_pages", { project: "Town", pages: [bakery] });
    expect((await send(loaf())).text).toContain("Page:");
    expect((await send(loaf("Page: bakery\n"))).worked).toBe(true);
    const page = (await ai.call("change_page", { project: "Town", page: "bakery", changed: "Bread costs more" })).text;
    expect(page).toContain("`buy-a-loaf`");
    await ai.call("test_again", { project: "Town", cases: ["buy-a-loaf"], why: "Bread costs more" });
    const list = (await ai.call("list_cases", { project: "Town", state: "never_tested" })).text;
    expect(list).toContain('never tested, and marked: "Bread costs more"');
  });

  it("labels one and takes it out, and Dogear hears of all of it", async () => {
    await ai.call("label_cases", { project: "Town", cases: [{ case: "buy-a-loaf", about: "Ana" }] });
    expect((await ai.call("read_case", { project: "Town", case: "buy-a-loaf" })).text).toContain("About: Ana");
    await ai.call("remove_case", { project: "Town", case: "buy-a-loaf" });
    const { done } = await server.dogear<News>("news");
    expect(done.map(({ did }) => did.did)).toEqual(["cases", "page", "cases", "page_changed", "test_again", "cases_labelled", "case_removed"]);
  });
});
