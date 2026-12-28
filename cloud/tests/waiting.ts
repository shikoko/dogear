// An AI's program that holds on to a wait, as Claude's own servers do it for a session in the cloud.
import { expect } from "vitest";
import type { letIn } from "./server";

const META = {
  "io.modelcontextprotocol/protocolVersion": "2026-07-28",
  "io.modelcontextprotocol/clientCapabilities": { extensions: { "io.modelcontextprotocol/tasks": {} } },
  "io.modelcontextprotocol/clientInfo": { name: "claude", version: "1" },
};

export interface Wait {
  resultType: string;
  taskId: string;
  status: string;
  pollIntervalMs: number;
  result?: { content: { text: string }[] };
}

export function waiting(ai: Awaited<ReturnType<typeof letIn>>) {
  let id = 0;
  async function ask(method: string, params: object) {
    const said = await ai.say({ jsonrpc: "2.0", id: ++id, method, params: { ...params, _meta: META } });
    const answer = (await said.json()) as { id: number; result: Wait; error?: { message: string } };
    expect(answer.id).toBe(id);
    return answer;
  }
  return {
    ask,
    wait: async (asked: object) => (await ask("tools/call", { name: "wait_for_person", arguments: asked })).result,
    how: async ({ taskId }: Wait) => (await ask("tasks/get", { taskId })).result,
  };
}
