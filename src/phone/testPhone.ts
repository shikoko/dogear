// A stand-in for the cloud copy's server, for the phone's tests.
import { vi } from "vitest";
import type { Listed } from "../api";
import type { Look, Seen } from "./server";

export function note(id: string, text: string, words: Partial<Listed["note"]> = {}): Listed {
  const about = { app: "", window: "", at: "2026-12-24T18:42:10+02:00", clipSeconds: 0, problem: "", clip: "", frames: [], picture: "picture.png" };
  const all = { text, status: "check" as const, ...about, fix: `Fixed ${id}`, ...words };
  return { project: "Town", id, folder: `/notes/Town/${id}`, unreadable: "", note: all };
}

export type Said = { status: number; said: object } | "offline";

/** What the server has, and what was asked of it. What `answers` has for something is said instead. */
export function serverWith(seen: Partial<Seen>, rest: Partial<Look> = {}) {
  const asked: [string, Record<string, unknown>][] = [];
  const answers: Record<string, () => Said | Promise<Said>> = {};
  const its = {
    asked,
    answers,
    look: {
      me: { number: 1, name: "Ana", locks: false, isOwner: true },
      projects: [{ project: "Town", name: "Lantern Town" }],
      project: "Town",
      stamp: "one",
      people: [],
      seen: { notes: [], plans: [], pages: [], cases: [], ...seen },
      ...rest,
    } as Look,
    /** Everything that was done, without how things are. */
    did: () => asked.filter(([what]) => what === "do").map(([, doing]) => Object.fromEntries(Object.entries(doing).filter(([name]) => name !== "once"))),
  };
  vi.stubGlobal("fetch", async (address: string, { body }: { body: string }) => {
    const what = address.replace("/phone/", "");
    const said = typeof body === "string" ? (JSON.parse(body) as Record<string, unknown>) : {};
    asked.push([what, said]);
    const answer = (await answers[what]?.()) ?? { status: 200, said: what === "look" ? its.look : { done: true } };
    if (answer === "offline") throw new TypeError("Failed to fetch");
    return Response.json(answer.said, { status: answer.status });
  });
  return its;
}
