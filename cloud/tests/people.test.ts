// @vitest-environment node
// Inviting people to a project, and who sees what.
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { start, type Started } from "./server";
import { join, SECRETS, someone } from "./team";

const built = existsSync(fileURLToPath(new URL("../dist/server.js", import.meta.url)));
const PLAN = "Town/plans/lamps.md";
const NOTE = "Town/2026-12-24 184210 the-door-is-stuck/note.json";

describe.skipIf(!built)("sharing a project", () => {
  let server: Started;
  let owner: ReturnType<typeof someone>;
  beforeEach(async () => {
    server = await start();
    owner = someone(server);
    const set = [PLAN, NOTE, "Town/pc.json", "Diary/plans/secret.md"].map((path) => ({ path, text: `{"is":"${path}"}`, stamp: "one" }));
    await server.dogear("change", { after: 0, set, gone: [] });
    expect(await owner.ask("share", { project: "Town", name: "Lantern Town", as: "Bogdan" })).toEqual({ done: true });
  }, 30_000);
  afterEach(() => server.stop());

  it("starts with what was in the cloud copy", async () => {
    const town = await owner.town();
    expect(town).toMatchObject({ name: "Lantern Town", members: [{ person: 1, git: true }], locks: [], invited: [], more: false });
    // A note comes last, and what's on the owner's PC isn't the project's.
    expect(town.changed.map(({ path }) => path)).toEqual([PLAN, NOTE]);
    expect(town.changed[0].text).toContain("lamps");
    expect((await owner.town(town.changed[0].number)).changed.map(({ path }) => path)).toEqual([NOTE]);
    // The copying that's only the owner's doesn't have it any more, and can't change it.
    expect(Object.keys(await server.dogear("have"))).toEqual(["Town/pc.json", "Diary/plans/secret.md"]);
    const old = await server.dogear<{ problem: string }>("change", { after: 0, set: [], gone: [PLAN] });
    expect(old.problem).toContain("Update Dogear");
    expect((await owner.town()).changed).toHaveLength(2);
  });

  it("lets someone in once with an invitation", async () => {
    const { code } = await owner.ask<{ code: string }>("invite", { project: "Town" });
    expect((await owner.town()).invited).toHaveLength(1);
    const ana = someone(server, SECRETS.ana);
    const about = { by: "Bogdan", project: "Town", name: "Lantern Town", plans: 1, notes: 1, films: 0 };
    expect(await ana.ask("invitation", { code })).toEqual(about);
    expect(await ana.news()).toMatchObject({ problem: "This Dogear isn't in a project here." });
    expect(await ana.ask("join", { code, name: " bogdan" })).toMatchObject({ problem: expect.stringContaining("already") });
    expect(await ana.ask("join", { code, name: "Everyone" })).toMatchObject({ problem: expect.stringContaining("already") });
    expect(await ana.ask("join", { code, name: " " })).toMatchObject({ problem: "Say what you're called." });
    expect(await ana.ask("join", { code, name: "Ana" })).toEqual({ me: 2, project: "Town" });
    // Its answer can get lost.
    expect(await ana.ask("join", { code, name: "Ana" })).toEqual({ me: 2, project: "Town" });
    const { me, people, projects } = await ana.news({ Town: 0, Diary: 0 });
    expect({ me, people }).toEqual({ me: 2, people: [{ number: 1, name: "Bogdan", was: [] }, { number: 2, name: "Ana", was: [] }] });
    expect(projects.Diary).toBeNull();
    expect(projects.Town?.changed).toHaveLength(2);
    expect(projects.Town?.invited).toBeUndefined();
    // The link was for one person.
    const tom = someone(server, SECRETS.tom);
    expect(await tom.ask("join", { code, name: "Tom" })).toMatchObject({ problem: expect.stringContaining("doesn't work any more") });
    expect(await tom.ask("invitation", { code: "guessed" })).toMatchObject({ problem: expect.stringContaining("doesn't work") });
    expect((await owner.town()).invited).toEqual([]);
  });

  it("has only one who invites and removes", async () => {
    const ana = await join(server, "Ana", SECRETS.ana);
    for (const [what, more] of Object.entries({ invite: {}, remove: { person: 1 }, git: { person: 2, does: true }, unshare: {} })) {
      expect(await ana.ask(what, { project: "Town", ...more })).toMatchObject({ problem: expect.stringContaining("Only the one") });
    }
    expect(await ana.ask("share", { project: "Diary", name: "", as: "Ana" })).toMatchObject({ problem: expect.stringContaining("Only") });
    expect(await owner.ask("remove", { project: "Town", person: 1 })).toMatchObject({ problem: expect.stringContaining("Stop sharing") });
    expect(await owner.ask("git", { project: "Town", person: 2, does: true })).toEqual({ done: true });
    expect((await ana.town()).members.map(({ git }) => git)).toEqual([true, true]);
    const { code, id } = await owner.ask<{ code: string; id: number }>("invite", { project: "Town" });
    await owner.ask("take-back", { project: "Town", id });
    const tom = someone(server, SECRETS.tom);
    expect(await tom.ask("join", { code, name: "Tom" })).toMatchObject({ problem: expect.stringContaining("Ask for a new one") });
  });

  it("closes the project for someone who leaves, and keeps their name", async () => {
    const ana = await join(server, "Ana", SECRETS.ana);
    await ana.ask("start", { project: "Town", plan: "lamps" });
    await owner.ask("remove", { project: "Town", person: 2 });
    expect((await ana.news()).projects).toEqual({ Town: null });
    expect(await ana.change([{ path: PLAN, was: 0, text: "" }])).toMatchObject({ problem: "You aren't in this project any more." });
    expect(await ana.ask("join", { code: ana.code, name: "Ana" })).toMatchObject({ problem: expect.stringContaining("new one") });
    const { people, projects } = await owner.news();
    expect(people.map(({ name }) => name)).toEqual(["Bogdan", "Ana"]);
    expect(projects.Town).toMatchObject({ members: [{ person: 1 }], locks: [] });
    // With another invitation it's the same person.
    expect((await join(server, "Ana", SECRETS.ana)).joined).toEqual({ me: 2, project: "Town" });
    await ana.ask("leave", { project: "Town" });
    expect((await owner.town()).members).toHaveLength(1);
  });

  it("knows people by the names they had", async () => {
    const [ana, tom] = [await join(server, "Ana", SECRETS.ana), await join(server, "Tom", SECRETS.tom)];
    await ana.ask("name", { name: "Ana P" });
    expect((await tom.news()).people[1]).toEqual({ number: 2, name: "Ana P", was: ["Ana"] });
    expect(await tom.ask("name", { name: "ana" })).toMatchObject({ problem: expect.stringContaining("already") });
    await ana.ask("name", { name: "Ana" });
    expect((await tom.news()).people[1]).toEqual({ number: 2, name: "Ana", was: ["Ana P"] });
  });

  it("tells everyone what each PC has", async () => {
    const ana = await join(server, "Ana", SECRETS.ana);
    const pc = { branch: "develop", behind: 3 };
    await ana.news({ Town: 0 }, { Town: pc });
    await ana.news();
    expect((await owner.town()).members[1]).toMatchObject({ person: 2, pc });
    expect(await ana.news({ Town: 0 }, { Town: "x".repeat(5_000) })).toMatchObject({ problem: expect.stringContaining("too much") });
  });

  it("gives it all back to the owner once it isn't shared", async () => {
    const ana = await join(server, "Ana", SECRETS.ana);
    const { revision } = await server.dogear<{ revision: number }>("news");
    await owner.ask("unshare", { project: "Town" });
    // The owner's Dogear looks at it all again.
    expect((await server.dogear<{ revision: number }>("news")).revision).toBeGreaterThan(revision);
    expect((await ana.news()).projects).toEqual({ Town: null });
    expect((await owner.news()).projects).toEqual({ Town: null });
    expect(Object.keys(await server.dogear("have"))).toHaveLength(4);
    expect(await server.dogear("change", { after: 0, set: [], gone: [PLAN] })).toHaveProperty("revision");
  });

  it("answers only what it knows", async () => {
    const asked = (path: string, body: string, method = "POST") =>
      server.ask(path, { method, headers: { Authorization: "Bearer no" }, ...(method === "POST" ? { body } : {}) });
    expect((await asked("/shared/news", "", "GET")).status).toBe(405);
    expect((await asked("/shared/news", "no")).status).toBe(400);
    expect((await asked("/shared/news", "{}")).status).toBe(409);
    expect(await owner.ask("dance", { project: "Town" })).toMatchObject({ problem: expect.stringContaining("no such thing") });
    expect(await owner.ask("share", { project: "..", name: "", as: "Bogdan" })).toMatchObject({ problem: expect.stringContaining("can't") });
    expect(await owner.ask("share", { project: 7 })).toMatchObject({ problem: expect.stringContaining("(project)") });
  });
});
