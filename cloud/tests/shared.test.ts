// @vitest-environment node
// Several PCs and an AI that work on one project.
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { letIn, start, type Started } from "./server";
import { type Edit, join, SECRETS, someone } from "./team";

const built = existsSync(fileURLToPath(new URL("../dist/server.js", import.meta.url)));
const PLAN = "Town/plans/lamps.md";
const ANSWERS = "Town/plans/lamps.json";
const ID = "2026-12-24 184210 the-door-is-stuck";
const NOTE = `Town/${ID}/note.json`;
const PICTURE = `Town/${ID}/picture.png`;
const note = (status: string) => JSON.stringify({ text: "The door is stuck", status, picture: "picture.png" });

describe.skipIf(!built)("a shared project", () => {
  let server: Started;
  let owner: ReturnType<typeof someone>;
  let ana: ReturnType<typeof someone>;
  beforeEach(async () => {
    server = await start();
    owner = someone(server);
    await owner.ask("share", { project: "Town", name: "Lantern Town", as: "Bogdan" });
    ana = await join(server, "Ana", SECRETS.ana);
  }, 30_000);
  afterEach(() => server.stop());

  /** Sends a picture, and gives what to change with it. */
  async function picture(who: typeof ana, path: string, bytes: string, was = 0): Promise<Edit> {
    const [room] = (await who.ask<{ key: string; link: string }[]>("room", { project: "Town", sizes: [bytes.length] }))!;
    expect((await fetch(room.link, { method: "PUT", body: bytes })).status).toBe(200);
    return { path, was, key: room.key };
  }

  it("brings what one PC changed to the others", async () => {
    const { numbers } = await ana.change([{ path: NOTE, was: 0, text: note("new") }, await picture(ana, PICTURE, "a picture")]);
    // The picture comes before the words that are about it.
    expect((await owner.town()).changed).toEqual([
      { path: PICTURE, number: numbers![PICTURE], size: 9 },
      { path: NOTE, number: numbers![NOTE], text: note("new"), at: expect.closeTo(Date.now(), -5) },
    ]);
    const [link, none] = await owner.ask<(string | null)[]>("links", { project: "Town", paths: [PICTURE, "Town/other/a.png"] });
    expect(await (await fetch(link!)).text()).toBe("a picture");
    expect(none).toBeNull();
    const gone = await owner.change([], [PICTURE, NOTE].map((path) => ({ path, was: numbers![path] })));
    const after = Math.max(...Object.values(numbers!));
    expect((await ana.town(after)).changed).toEqual([PICTURE, NOTE].map((path) => ({ path, number: gone.numbers![path] })));
    expect((await owner.news()).used).toBe(0);
  });

  it("changes nothing for one who hasn't seen the last change", async () => {
    const { numbers } = await ana.change([{ path: NOTE, was: 0, text: note("new") }]);
    const late = [{ path: NOTE, was: 0, text: note("claude") }, { path: PLAN, was: 0, text: "# Lamps" }];
    expect(await owner.change(late)).toEqual({ behind: [NOTE] });
    expect((await owner.town()).changed.map(({ text }) => text)).toEqual([note("new")]);
    late[0].was = numbers![NOTE];
    expect(await owner.change(late)).toHaveProperty("numbers");
    // It isn't there again for one who thinks that it's still as it was.
    expect(await ana.change([], [{ path: NOTE, was: numbers![NOTE] }])).toEqual({ behind: [NOTE] });
  });

  it("locks a plan for whoever starts it first", async () => {
    const [plan, project] = ["lamps", "Town"];
    await owner.change([{ path: PLAN, was: 0, text: "# Lamps" }]);
    const lock = await ana.ask<{ person: number; since: number }>("start", { project, plan });
    expect(lock.person).toBe(2);
    expect(await owner.ask("start", { project, plan })).toEqual(lock);
    expect(await ana.ask("start", { project, plan })).toEqual(lock);
    const answers = (was: number, text: string) => [{ path: ANSWERS, was, text }];
    expect(await owner.change(answers(0, "{}"))).toMatchObject({ locked: { plan, person: 2 } });
    const { numbers } = await ana.change(answers(0, '{"on":"one"}'));
    // The plan itself can still get better meanwhile.
    expect(await owner.change([{ path: PLAN, was: (await owner.town()).changed[0].number, text: "# The lamps" }])).toHaveProperty("numbers");

    // Taking over needs to know from whom.
    expect(await owner.ask("start", { project, plan, from: 7 })).toMatchObject({ person: 2 });
    expect(await owner.ask("start", { project, plan, from: 2 })).toMatchObject({ person: 1 });
    expect(await ana.change(answers(numbers![ANSWERS], "{}"))).toMatchObject({ locked: { person: 1 } });
    expect((await ana.town()).changed.at(-1)).toMatchObject({ text: "# The lamps" });
    expect((await ana.town()).changed.find(({ path }) => path === ANSWERS)?.text).toBe('{"on":"one"}');

    // Only whoever has it hands it back.
    await ana.ask("back", { project, plan });
    expect((await ana.town()).locks).toHaveLength(1);
    await owner.ask("back", { project, plan });
    expect((await ana.town()).locks).toEqual([]);
    await ana.ask("start", { project, plan });
    await owner.change([], [{ path: PLAN, was: (await owner.town()).changed.at(-1)!.number }]);
    expect((await ana.town()).locks).toEqual([]);
  });

  it("gives everyone what an AI did, and nothing to do again", async () => {
    const ai = await letIn(server);
    const settings = JSON.stringify({ apps: [{ exe: "", project: "Town" }], names: {} });
    await server.dogear("change", { after: 0, set: [{ path: "settings.json", text: settings, stamp: "one" }], gone: [] });
    const { numbers } = await ana.change([{ path: NOTE, was: 0, text: note("new") }]);
    expect((await ai.call("read_note", { note: `Town/${ID}` })).worked).toBe(true);
    const { changed } = await ana.town(numbers![NOTE]);
    expect(changed.map(({ path }) => path)).toEqual([NOTE]);
    expect(JSON.parse(changed[0].text!)).toMatchObject({ text: "The door is stuck", status: "claude" });
    expect(await server.dogear("news")).toMatchObject({ done: [] });
    const text = "# Lamps\n\n- [ ] The lamps are on";
    expect((await ai.call("send_plan", { project: "Town", plan: text })).text).not.toContain("problem");
    expect((await owner.town(changed[0].number)).changed.map(({ path }) => path)).toEqual([expect.stringMatching(/^Town\/plans\/.*\.md$/)]);
  });

  it("tells an AI who did what, and who is on a plan", async () => {
    const ai = await letIn(server);
    const settings = JSON.stringify({ apps: [{ exe: "", project: "Town" }], names: {} });
    await server.dogear("change", { after: 0, set: [{ path: "settings.json", text: settings, stamp: "one" }], gone: [] });
    await ana.ask("start", { project: "Town", plan: "lamps" });
    const said = { verdict: "wrong", text: "Too dark", by: 2, at: "2026-12-29T03:00:00+00:00" };
    const seen = JSON.stringify({ text: "The door is stuck", status: "new", by: 2, also: [{ by: 1, at: "" }] });
    await ana.change([
      { path: NOTE, was: 0, text: seen },
      { path: PLAN, was: 0, text: "# Lamps\n- Look\n- Walk" },
      { path: ANSWERS, was: 0, text: JSON.stringify({ steps: { look: said } }) },
    ]);
    expect((await ai.call("list_notes", { project: "Town" })).text).toContain("made by Ana, Bogdan saw the same");
    const { text } = await ai.call("read_results", { project: "Town" });
    expect(text).toContain("Tested by Ana (last answer 2026-12-29 03:00).\nAna is on this plan now.");
    expect(text).toContain("Wrong, says Ana: Look");
  });

  it("only takes files that Dogear could have", async () => {
    const wrong = [
      "Town/../Diary/plans/a.md",
      "Town/plans/..",
      "Town/plans/a.exe",
      "Town/a\\b/note.json",
      "Town/.fixed.json",
      "Town/plans/.lock.json",
      "Town/con/note.json",
      "Town/plans/a.md.",
      "Town/plans/a:b.md",
      "Town/a/b/c/d.md",
      "Town/pc.json",
      "Diary/plans/a.md",
      "settings.json",
    ];
    for (const path of wrong) {
      expect(await ana.change([{ path, was: 0, text: "" }]), path).toMatchObject({ problem: expect.stringContaining("a file like that") });
    }
    const long = { path: PLAN, was: 0, text: "x".repeat(600_000) };
    expect(await ana.change([long])).toMatchObject({ problem: "That's too long to share." });
    expect((await owner.town()).changed).toEqual([]);
    const sent = await picture(ana, PICTURE, "a picture");
    expect(await ana.change([{ ...sent, key: "dogear/other" }])).toHaveProperty("problem");
    expect(await ana.ask("change", { project: "Town", set: [{ path: PLAN }], gone: [] })).toMatchObject({ problem: expect.stringContaining("(set)") });
  });

  it("gives a lot in more than one answer", async () => {
    const set = Array.from({ length: 10 }, (_, at) => ({ path: `Town/plans/${at}.md`, was: 0, text: String(at).repeat(490_000) }));
    await ana.change(set);
    const first = await owner.town();
    expect(first.more).toBe(true);
    const second = await owner.town(first.changed.at(-1)!.number);
    expect(second.more).toBe(false);
    expect([...first.changed, ...second.changed].map(({ path }) => path)).toEqual(set.map(({ path }) => path));
  });
});
