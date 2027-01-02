// @vitest-environment node
// What you see and say on your iPhone, and how it gets to the PC.
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { code, type OnePhone, phone } from "./phone";
import { start, type Started } from "./server";
import { join, SECRETS, someone } from "./team";

const built = existsSync(fileURLToPath(new URL("../dist/server.js", import.meta.url)));
const ID = "2026-12-24 184210 the-door";
const AT = `Town/${ID}`;
const NOTE = {
  ...{ text: "The door is stuck", picture: "picture.png", clip: "clip.mp4" },
  ...{ status: "check", fix: "Moved it", fixPicture: "fix.png" },
};
const JPEG = new Uint8Array([0xff, 0xd8, 0xff, 0xe0, ...new TextEncoder().encode("a picture")]);
const FILES = {
  "picture.png": "the whole picture",
  "picture.png.small.jpg": "a small one",
  "clip.mp4": "0123456789",
  "fix.png": "the fix",
  "fix.png.small.jpg": "small fix",
};

interface News {
  revision: number;
  done: { number: number; did: Record<string, unknown> }[];
}

describe.skipIf(!built)("notes on an iPhone", () => {
  let server: Started;
  let owner: ReturnType<typeof someone>;
  let mine: OnePhone;

  /** As the PC copies them. */
  async function copy(files: Record<string, string>, words: Record<string, unknown>, after = 0) {
    const all = Object.entries(files);
    const rooms = await server.dogear<{ key: string; link: string }[]>("room", { sizes: all.map(([, text]) => text.length) });
    await Promise.all(rooms.map(({ link }, at) => fetch(link, { method: "PUT", body: all[at][1] })));
    const set = all.map(([path], at) => ({ path, stamp: `its-${path}`, key: rooms[at].key }));
    const inWords = (it: unknown) => (typeof it === "string" ? it : JSON.stringify(it));
    const texts = Object.entries(words).map(([path, it]) => ({ path, stamp: "one", text: inWords(it) }));
    return server.dogear("change", { after, set: [...set, ...texts], gone: [] });
  }
  const news = () => server.dogear<News>("news");
  const has = async () => server.dogear<Record<string, string>>("have");

  beforeEach(async () => {
    server = await start();
    owner = someone(server);
    await copy(Object.fromEntries(Object.entries(FILES).map(([name, text]) => [`${AT}/${name}`, text])), {
      "settings.json": { apps: [{ exe: "", project: "Town" }], names: {} },
      [`${AT}/note.json`]: NOTE,
      "Town/plans/rain.md": "# Rain\nBranch: rain\n\n- Look up\n",
      "Town/pages/oil.md": "# Oil\nPage: oil\nKind: Things\n\nYou press it.\n",
      "Town/pages/.seen.json": {},
    });
    mine = phone(server);
    await mine.comesIn(await code(owner));
  }, 30_000);
  afterEach(() => server.stop());

  it("shows everything, and sends it again only if something changed", async () => {
    const { said } = await mine.look();
    expect(said.seen).toMatchObject({ notes: [{ id: ID, project: "Town", note: NOTE }], plans: [{ title: "Rain" }], cases: [] });
    expect(said.seen.pages).toMatchObject([{ title: "Oil", isNew: true }]);
    expect((await mine.look({ stamp: said.stamp })).said).toEqual({ same: true });
    expect((await mine.does("page", { name: "oil" })).said).toEqual({ done: true });
    const next = (await mine.look({ stamp: said.stamp })).said;
    expect(next.seen.pages).toMatchObject([{ isNew: false }]);
    expect((await news()).done).toMatchObject([{ did: { did: "page_opened", project: "Town", page: "oil" } }]);
  });

  it("sends pictures and videos, also in parts, and no words", async () => {
    const whole = await mine.file(`${AT}/picture.png`);
    expect([whole.status, whole.headers.get("Content-Type"), await whole.text()]).toEqual([200, "image/png", FILES["picture.png"]]);
    expect(whole.headers.get("Cache-Control")).toBe("private, no-store");
    const small = await server.ask(`/phone/file/${encodeURI(AT)}/picture.png?small`, { headers: { Cookie: mine.its.cookie } });
    expect([small.headers.get("Content-Type"), await small.text()]).toEqual(["image/jpeg", "a small one"]);
    const parts = {
      "bytes=0-1": ["01", "bytes 0-1/10"],
      "bytes=4-": ["456789", "bytes 4-9/10"],
      "bytes=-3": ["789", "bytes 7-9/10"],
      "bytes=8-99": ["89", "bytes 8-9/10"],
    };
    for (const [Range, [text, which]] of Object.entries(parts)) {
      const part = await mine.file(`${AT}/clip.mp4`, { Range });
      expect([part.status, part.headers.get("Content-Range"), await part.text()]).toEqual([206, which, text]);
      expect(part.headers.get("Content-Length")).toBe(String(text.length));
    }
    expect((await mine.file(`${AT}/clip.mp4`, { Range: "bytes=10-" })).status).toBe(416);
    expect((await mine.file(`${AT}/note.json`)).status).toBe(404);
    expect((await mine.file(`${AT}/gone.png`)).status).toBe(404);
    expect((await server.ask(`/phone/file/${encodeURI(AT)}/picture.png`)).status).toBe(401);
    expect((await server.ask("/phone/file/%E0%A4%A", { headers: { Cookie: mine.its.cookie } })).status).toBe(404);
  });

  it("closes a note, once, and tells the PC", async () => {
    const before = await news();
    const asked = { project: "Town", what: "fixed", id: ID, fix: "Moved it", once: "a" };
    expect((await mine.ask("do", asked)).said).toEqual({ done: true });
    // The answer got lost, so the phone asks again.
    expect((await mine.ask("do", asked)).said).toEqual({ done: true });
    expect((await mine.ask("do", { ...asked, once: "b" })).said.problem).toContain("changed since");
    expect((await mine.look()).said.seen.notes).toEqual([]);
    const { done, revision } = await news();
    expect(revision).toBeGreaterThan(before.revision);
    expect(done).toMatchObject([{ did: { did: "closed", project: "Town", note: { id: ID }, fix: "Moved it" } }]);
    // The PC has to do it first.
    expect(await copy({}, { [`${AT}/note.json`]: NOTE })).toEqual({ behind: true });
  });

  it("gives the files of a fix that isn't one other names, as the PC does", async () => {
    await mine.does("still-wrong", { id: ID, fix: "Moved it", text: "It's in the flowers" });
    const [{ note }] = (await mine.look()).said.seen.notes;
    expect(note).toMatchObject({ status: "claude", stillWrong: [{ text: "It's in the flowers", fix: "Moved it", fixPicture: "fix-1.png" }] });
    expect(await (await mine.file(`${AT}/fix-1.png`)).text()).toBe("the fix");
    expect((await mine.file(`${AT}/fix.png`)).status).toBe(404);
    const there = await has();
    // It's the same file, so the PC needn't send it again.
    expect(there).toMatchObject({ [`${AT}/fix-1.png`]: `its-${AT}/fix.png`, [`${AT}/fix-1.png.small.jpg`]: `its-${AT}/fix.png.small.jpg` });
    expect(Object.keys(there).filter((path) => path.startsWith(`${AT}/fix.`))).toEqual([]);
    expect((await news()).done).toMatchObject([{ did: { did: "sent_back", text: "It's in the flowers" } }]);
  });

  it("makes a note, with a picture after it", async () => {
    const at = new Date().toISOString().replace(/\.\d+Z$/, "+00:00");
    const { id } = (await mine.does("note", { text: "The baker closes too late", at })).said;
    expect(id).toBe(`${at.slice(0, 10)} ${at.slice(11, 19).replaceAll(":", "")} the-baker-closes-too-late`);
    expect((await mine.sends(id, new TextEncoder().encode("<svg>"))).said.problem).toContain("can't be sent");
    expect((await mine.sends("2026-12-24 184210 not-one", JPEG)).status).toBe(409);
    expect((await mine.sends(id, JPEG)).said).toEqual({ done: true });
    expect(new Uint8Array(await (await mine.file(`Town/${id}/picture.jpg`)).arrayBuffer())).toEqual(JPEG);
    const [made] = (await mine.look()).said.seen.notes;
    expect(made).toMatchObject({ id, note: { text: "The baker closes too late", status: "new", picture: "picture.jpg" } });
    const { done } = await news();
    const picture = expect.stringMatching(/^[0-9a-f]{32}\.jpg$/);
    expect(done).toMatchObject([{ did: { did: "noted", id } }, { did: { did: "pictured", id, picture } }]);
    const { link } = await server.dogear<{ link: string }>("sent", { name: done[1].did.picture });
    expect(new Uint8Array(await (await fetch(link)).arrayBuffer())).toEqual(JPEG);
  });

  it("changes a shared project for everyone", async () => {
    await owner.ask("share", { project: "Town", name: "Lantern Town", as: "Bogdan" });
    const ana = await join(server, "Ana", SECRETS.ana);
    const hers = phone(server);
    await hers.comesIn(await code(ana));
    const last = Math.max(...(await owner.town()).changed.map(({ number }) => number));
    await hers.does("still-wrong", { id: ID, fix: "Moved it", text: "Not yet" });
    const { changed } = await owner.town(last);
    const there = (path: string) => changed.find((it) => it.path === `${AT}/${path}`);
    expect(there("fix-1.png")).toMatchObject({ size: FILES["fix.png"].length });
    expect(JSON.parse(there("note.json")!.text!)).toMatchObject({ status: "claude", stillWrong: [{ by: 2 }] });
    expect(there("fix-1.png")!.number).toBeLessThan(there("note.json")!.number);
    expect(there("fix.png")).toMatchObject({ path: `${AT}/fix.png` });
    expect(there("fix.png")).not.toHaveProperty("size");
    // Everyone has it from there, so the owner's PC has nothing to do again. But what the owner reads is only theirs.
    expect((await news()).done).toEqual([]);
    expect((await hers.does("page", { name: "oil" })).said).toEqual({ done: true });
    expect((await news()).done).toEqual([]);
    await mine.does("page", { name: "oil" });
    expect((await news()).done).toMatchObject([{ did: { did: "page_opened" } }]);
    expect((await owner.town(last)).changed.some(({ path }) => path.includes(".seen"))).toBe(false);
    // Ana tests the plan now, and the phone hears of it though no file changed.
    const { stamp } = (await mine.look()).said;
    await ana.ask("start", { project: "Town", plan: "rain" });
    const { seen } = (await mine.look({ stamp })).said;
    expect(seen.plans[0].held).toMatchObject({ name: "Ana" });
  });
});
