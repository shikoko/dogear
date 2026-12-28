// @vitest-environment node
// Films that an AI in the cloud sends: they go to Dogear on the PC, and only what's said about them stays here.
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { mp4 } from "./mp4";
import { letIn, start, type Started } from "./server";
import { waiting } from "./waiting";

const built = existsSync(fileURLToPath(new URL("../dist/server.js", import.meta.url)));
const FILM = "Town/films/the-dog-jumps";

interface News {
  done: { number: number; did: { did: string; film: { video: string } } }[];
}

describe.skipIf(!built)("preview films in the cloud copy", () => {
  let server: Started;
  let ai: Awaited<ReturnType<typeof letIn>>;
  beforeAll(async () => {
    server = await start();
    ai = await letIn(server);
    const text = JSON.stringify({ apps: [{ exe: "", project: "Town" }], names: {} });
    await server.dogear("change", { after: 0, set: [{ path: "settings.json", stamp: "one", text }], gone: [] });
  }, 30_000);
  afterAll(() => server.stop());

  async function send(codec: string) {
    const bytes = mp4({ size: 200_000, codec });
    const { text } = await ai.call("send_files", { files: [{ name: "jump.mp4", size: bytes.length }] });
    const [, name, link] = /as `([^`]+)`: .* "([^"]+)"/.exec(text) ?? [];
    expect((await fetch(link, { method: "PUT", body: new Uint8Array(bytes) })).status).toBe(200);
    const film = { title: "The dog jumps", look: "Do the paws slide?", video: name };
    return { name, bytes, said: await ai.call("send_films", { project: "Town", films: [film] }) };
  }

  it("takes a film, and Dogear can have it", async () => {
    expect((await send("hvc1")).said).toMatchObject({ worked: false, text: expect.stringContaining("isn't H.264") });
    const { name, bytes, said } = await send("avc1");
    expect(said).toMatchObject({ worked: true, text: expect.stringContaining("`the-dog-jumps`") });
    const { done } = await server.dogear<News>("news");
    expect(done.map(({ did }) => did)).toMatchObject([{ did: "film", name: "the-dog-jumps", film: { video: name } }]);
    const there = await server.dogear<{ link: string }>("sent", { name });
    expect(Buffer.from(await (await fetch(there.link)).arrayBuffer())).toEqual(bytes);
    expect(await server.dogear("have")).toHaveProperty(`${FILM}/film.json`);
  });

  it("ends a wait when you say that it looks right", async () => {
    const one = await waiting(ai).wait({ project: "Town", films: ["the-dog-jumps"] });
    expect(await waiting(ai).how(one)).toMatchObject({ status: "working" });
    // As Dogear sends it.
    const version = { file: "1.mp4", at: "2026-12-28T20:00:00+00:00", look: "Do the paws slide?", frame: 0.04 };
    const film = { title: "The dog jumps", versions: [{ ...version, rightAt: "2026-12-28T20:09:00+00:00" }] };
    const set = [{ path: `${FILM}/film.json`, stamp: "right", text: JSON.stringify(film) }];
    await server.dogear("change", { after: 99, set, gone: [`${FILM}/1.mp4`] });
    const over = await waiting(ai).how(one);
    expect(over.status).toBe("completed");
    expect(over.result?.content[0].text).toContain('the film `the-dog-jumps` ("The dog jumps"), version 1, looks right');
    expect((await ai.call("read_films", { project: "Town" })).text).toContain("looks right**");
  });
});
