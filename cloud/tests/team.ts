// The Dogears of people who share a project, for the tests.
import { DOGEAR, type Started } from "./server";

export interface Changed {
  path: string;
  number: number;
  text?: string;
  at?: number;
  size?: number;
}
export interface News {
  me: number;
  people: { number: number; name: string; was: string[] }[];
  projects: Record<
    string,
    | null
    | {
        name: string;
        members: { person: number; git: boolean; last: number; pc: unknown }[];
        locks: { plan: string; person: number; since: number; last: number }[];
        invited?: { id: number; until: number }[];
        changed: Changed[];
        more: boolean;
      }
  >;
  used: number;
}
export interface Edit {
  path: string;
  was: number;
  text?: string;
  key?: string;
}

/** One person's Dogear. The owner's has the secret that made the cloud copy. */
export function someone(server: Started, secret = DOGEAR) {
  async function ask<T>(what: string, body: object = {}): Promise<T> {
    const headers = { Authorization: `Bearer ${secret}` };
    return (await (await server.ask(`/shared/${what}`, { method: "POST", headers, body: JSON.stringify(body) })).json()) as T;
  }
  const news = (since: Record<string, number> = { Town: 0 }, pc = {}) => ask<News>("news", { since, pc });
  return {
    ask,
    news,
    town: async (since = 0) => (await news({ Town: since })).projects.Town!,
    change: (set: Edit[], gone: Omit<Edit, "text">[] = []) =>
      ask<{ numbers?: Record<string, number>; behind?: string[]; locked?: { person: number }; problem?: string }>("change", {
        project: "Town",
        set,
        gone,
      }),
  };
}

export const SECRETS = { ana: "ana-".repeat(10), tom: "tom-".repeat(10) };

/** The owner shares Town, and someone joins. */
export async function join(server: Started, name: string, secret: string) {
  const owner = someone(server);
  const { code } = await owner.ask<{ code: string }>("invite", { project: "Town" });
  const them = someone(server, secret);
  const joined = await them.ask<{ me: number; project: string; problem?: string }>("join", { code, name });
  return { ...them, code, joined };
}
