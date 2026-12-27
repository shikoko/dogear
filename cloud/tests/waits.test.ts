// @vitest-environment node
// An AI that waits until the person needs it, as Claude's own servers do it for a session in the cloud.
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { letIn, start, type Started } from "./server";

const built = existsSync(fileURLToPath(new URL("../dist/server.js", import.meta.url)));
const PLAN = "# Rain\nBranch: rain\n\n- Build\n  Run: npm run build\n- Stop: Tell me\n- Look up\n";
const META = {
  "io.modelcontextprotocol/protocolVersion": "2026-07-28",
  "io.modelcontextprotocol/clientCapabilities": { extensions: { "io.modelcontextprotocol/tasks": {} } },
  "io.modelcontextprotocol/clientInfo": { name: "claude", version: "1" },
};

interface Wait {
  resultType: string;
  taskId: string;
  status: string;
  pollIntervalMs: number;
  result?: { content: { text: string }[] };
}

describe.skipIf(!built)("a wait in the cloud copy", () => {
  let server: Started;
  let ai: Awaited<ReturnType<typeof letIn>>;
  beforeAll(async () => {
    server = await start();
    ai = await letIn(server);
  }, 30_000);
  afterAll(() => server.stop());

  let id = 0;
  async function ask(method: string, params: object) {
    const said = await ai.say({ jsonrpc: "2.0", id: ++id, method, params: { ...params, _meta: META } });
    const answer = (await said.json()) as { id: number; result: Wait; error?: { message: string } };
    expect(answer.id).toBe(id);
    return answer;
  }
  const wait = async () =>
    (await ask("tools/call", { name: "wait_for_person", arguments: { project: "Town", plans: ["rain"] } })).result;
  const how = async ({ taskId }: Wait) => (await ask("tasks/get", { taskId })).result;

  /** What the person did, as Dogear sends it. */
  async function person(texts: Record<string, unknown>) {
    const set = Object.entries(texts).map(([name, what]) => {
      const text = typeof what === "string" ? what : JSON.stringify(what);
      return { path: `Town/plans/${name}`, stamp: "one", text };
    });
    await server.dogear("change", { after: 99, set, gone: [] });
  }
  const run = (state: string, number: number) => ({
    count: 0,
    runs: [{ number, step: "build", command: "npm run build", at: "now", state, words: `\`npm run build\` ${state}.\n  error: no lamps` }],
  });

  it("ends when a command fails, and says so for as long as it's asked", async () => {
    await person({ "rain.md": PLAN });
    const one = await wait();
    expect(one).toMatchObject({ resultType: "task", status: "working", pollIntervalMs: 30_000 });
    expect(await how(one)).toMatchObject({ status: "working" });
    await person({ "rain.printed/runs.json": run("running", 1) });
    expect(await how(one)).toMatchObject({ status: "working" });
    await person({ "rain.printed/runs.json": run("failed", 1) });
    const over = await how(one);
    expect(over.status).toBe("completed");
    expect(over.result?.content[0].text).toContain('A command failed at "Build".\n`npm run build` failed.\n  error: no lamps');
    await person({ "rain.printed/runs.json": run("worked", 2) });
    expect(await how(one)).toEqual(over);
  });

  it("ends at a stop, and Dogear hears nothing of it", async () => {
    const two = await wait();
    expect(await how(two)).toMatchObject({ status: "working" });
    const steps = { build: { verdict: "done" } };
    await person({ "rain.json": { on: "tell me", begun: "", steps } });
    const { revision } = await server.dogear<{ revision: number }>("news");
    expect((await how(two)).result?.content[0].text).toContain('They\'re at a stop: "Tell me"');
    expect(await server.dogear("news")).toMatchObject({ revision, done: [] });
    expect(Object.keys(await server.dogear<object>("have"))).not.toContain(".waits.json");
  });

  it("can be given up, and one that never was is an error", async () => {
    const three = await wait();
    expect(await how(three)).toMatchObject({ status: "working" });
    expect((await ask("tasks/cancel", { taskId: three.taskId })).error).toBeUndefined();
    expect(await how(three)).toMatchObject({ status: "cancelled" });
    expect((await ask("tasks/get", { taskId: "wait-0" })).error?.message).toContain("no such wait");
  });

  it("doesn't look like an AI that uses Dogear", async () => {
    const four = await wait();
    const { asked } = await server.dogear<{ asked: object }>("news");
    await how(four);
    await how(four);
    expect((await server.dogear<{ asked: object }>("news")).asked).toEqual(asked);
  });
});
