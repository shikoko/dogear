// An iPhone, for the tests: it keeps its cookie, and has a passkey as Face ID would open it.
import { createHash, generateKeyPairSync, sign } from "node:crypto";
import { ADDRESS as AT, type Started } from "./server";
import type { someone } from "./team";

const HOST = new URL(AT).hostname;

export interface Code {
  letters: string;
  until: number;
  link: string;
}

export interface Answer {
  status: number;
  // What each asks is different, and the tests say what they want of it.
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  said: any;
}

export function phone(server: Started, cookie = "") {
  let once = 0;
  const its = { cookie, set: "" };

  async function post(what: string, body: string | Uint8Array, headers: Record<string, string> = {}): Promise<Answer> {
    const from = { Origin: AT, ...(its.cookie ? { Cookie: its.cookie } : {}), ...headers };
    const answer = await server.ask(`/phone/${what}`, { method: "POST", headers: from, body });
    for (const set of answer.headers.getSetCookie()) {
      its.set = set;
      its.cookie = set.includes("Max-Age=0") ? "" : set.split(";")[0];
    }
    return { status: answer.status, said: await answer.json() };
  }
  const ask = (what: string, asked: object = {}, headers?: Record<string, string>) => post(what, JSON.stringify(asked), headers);

  return {
    its,
    ask,
    /** Scans what the PC shows, and opens Dogear from the Home Screen. */
    async comesIn({ link }: Code) {
      const code = new URL(link).hash.slice(1);
      await ask("scanned", { code });
      return ask("in", { code });
    },
    look: (asked: object = {}) => ask("look", asked),
    does: (what: string, asked: object) => ask("do", { project: "Town", what, once: `${++once}`, ...asked }),
    sends: (id: string, picture: Uint8Array) => post(`picture?${new URLSearchParams({ project: "Town", id, once: `${++once}` })}`, picture),
    file: (path: string, headers: Record<string, string> = {}) =>
      server.ask(`/phone/file/${path.split("/").map(encodeURIComponent).join("/")}`, { headers: { Cookie: its.cookie, ...headers } }),
  };
}

export type OnePhone = ReturnType<typeof phone>;

/** Someone's Dogear on the PC shows a code. */
export const code = (theirs: ReturnType<typeof someone>) => theirs.ask<Code>("phone-code");

/** A passkey, as an iPhone makes one and signs with it. `seen` is false if Face ID saw somebody else. */
export function passkey(at = AT) {
  const { privateKey, publicKey } = generateKeyPairSync("ec", { namedCurve: "P-256" });
  const said = (type: string, challenge: string) =>
    Buffer.from(JSON.stringify({ type, challenge: Buffer.from(challenge).toString("base64url"), origin: at, crossOrigin: false }));
  const about = (seen: boolean) => Buffer.concat([createHash("sha256").update(HOST).digest(), Buffer.from([seen ? 0x1d : 0x19, 0, 0, 0, 0])]);
  return {
    made: (challenge: string) => ({
      passkey: "its-name",
      client: said("webauthn.create", challenge).toString("base64url"),
      about: about(true).toString("base64url"),
      public: publicKey.export({ type: "spki", format: "der" }).toString("base64url"),
    }),
    signed(challenge: string, seen = true) {
      const [client, its] = [said("webauthn.get", challenge), about(seen)];
      const signature = sign("sha256", Buffer.concat([its, createHash("sha256").update(client).digest()]), privateKey);
      return { client: client.toString("base64url"), about: its.toString("base64url"), signature: signature.toString("base64url") };
    },
  };
}
