// @vitest-environment node
// An AI that waits for new notes. That can end without anything coming, so the server mustn't keep saying what it said.
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { given, letIn, start, type Started } from "./server";
import { type Wait, waiting } from "./waiting";

const built = existsSync(fileURLToPath(new URL("../dist/server.js", import.meta.url)));
/** On this server a minute takes a second. Until it's asked something, it's 1970 there. */
const FAST = `{
  const real = Date;
  let began = 0;
  const now = () => (began ||= real.now()) + (real.now() - began) * 60;
  globalThis.Date = class extends real {
    constructor(...at) { super(...(at.length ? at : [now()])); }
    static now = now;
  };
}
`;
const PLAN = "# Rain\nBranch: rain\n\n- Build\n- Look up\n";
const NOTE = "2026-12-28 201500 the-lamps";

describe.skipIf(!built)("a wait for new notes in the cloud copy", () => {
  let server: Started;
  let ai: Awaited<ReturnType<typeof letIn>>;
  let one: Wait;
  beforeAll(async () => {
    const its = given();
    server = await start({ ...its, server: its.server + FAST });
    ai = await letIn(server);
  }, 30_000);
  afterAll(() => server.stop());

  let sent = 0;
  async function dogear(path: string, what: unknown) {
    const text = typeof what === "string" ? what : JSON.stringify(what);
    await server.dogear("change", { after: 99, set: [{ path, stamp: String(++sent), text }], gone: [] });
  }
  const note = (more: object) =>
    dogear(`Town/${NOTE}/note.json`, {
      ...{ text: "The lamps are too dark", status: "new", at: new Date().toISOString() },
      ...{ picture: "picture.png", clipSeconds: 4, plan: "rain", step: "look up", ...more },
    });

  it("goes on while the video is on its way", async () => {
    await dogear("Town/plans/rain.md", PLAN);
    one = await waiting(ai).wait({ project: "Town", notes: true });
    expect(one).toMatchObject({ resultType: "task", status: "working" });
    await note({ saving: true });
    // Two minutes there.
    await new Promise((done) => setTimeout(done, 2000));
    expect(await waiting(ai).how(one)).toMatchObject({ status: "working" });
  });

  it("ends a minute after the note is all there, though nothing else comes", async () => {
    await note({ clip: "clip.mp4" });
    expect(await waiting(ai).how(one)).toMatchObject({ status: "working" });
    const over = await vi.waitFor(
      async () => {
        const now = await waiting(ai).how(one);
        expect(now.status).toBe("completed");
        return now;
      },
      { timeout: 10_000, interval: 200 },
    );
    const said = `- \`Town/${NOTE}\`, at "Look up" in the test plan \`rain\` ("Rain")\n  > The lamps are too dark`;
    expect(over.result?.content[0].text).toContain(said);
    // Nobody has taken it, so Dogear has nothing to do.
    expect(await server.dogear("news")).toMatchObject({ done: [] });
    expect((await ai.call("list_notes", {})).text).toContain("new");
    expect(await waiting(ai).wait({ project: "Town", notes: true })).toMatchObject({ status: "working" });
  }, 20_000);
});
