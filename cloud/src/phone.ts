// What an iPhone asks the server, at /phone. Its key is in a cookie that no page can read, and only this server gets it. What
// it's told is kept nowhere on the way, and not on the phone either.
import type { Box } from "./box";
import type { Env } from "./env";
import { PAGE } from "./page";
import type { Told } from "./phone-asks";

/** With this beginning, a browser only takes it over HTTPS from this very server, and no other one can set it. */
const COOKIE = "__Host-dogear";
const KEPT = 400 * 24 * 60 * 60;
const KEY = new RegExp(`(?:^|;\\s*)${COOKIE}=([0-9a-f]{64})(?:;|$)`);
/** What a phone can ask before it has a key. */
const BEFORE = ["scanned", "in"];
const BIGGEST = 10_000_000;

const PRIVATE = {
  "Cache-Control": "private, no-store",
  "Cross-Origin-Resource-Policy": "same-origin",
  "Referrer-Policy": "no-referrer",
  "X-Content-Type-Options": "nosniff",
};

const keyIn = (request: Request) => KEY.exec(request.headers.get("Cookie") ?? "")?.[1] ?? "";

function answer({ status, said, key }: Told): Response {
  const headers = new Headers({ ...PRIVATE, "Content-Type": "application/json", "Dogear-Page": PAGE });
  if (key !== undefined) {
    headers.set("Set-Cookie", `${COOKIE}=${key}; Path=/; Max-Age=${key ? KEPT : 0}; Secure; HttpOnly; SameSite=Strict`);
  }
  return new Response(said, { status, headers });
}

const no = (status: number, said: object = {}) => answer({ status, said: JSON.stringify(said) });

/** A picture or a video, or the part of it that the phone plays next. */
async function file(request: Request, env: Env, box: DurableObjectStub<Box>, name: string): Promise<Response> {
  let path;
  try {
    path = decodeURIComponent(name);
  } catch {
    return no(404);
  }
  const small = new URL(request.url).searchParams.has("small");
  const found = await box.phone({ what: "file", key: keyIn(request), asked: { path, small } });
  if (found.status !== 200) return answer(found);
  const { key, size, type } = JSON.parse(found.said) as { key: string; size: number; type: string };
  // Only one part, as that's all a phone asks for.
  const [, from, to] = /^bytes=(\d*)-(\d*)$/.exec(request.headers.get("Range") ?? "") ?? [];
  const isPart = Boolean(from || to);
  const start = from ? Number(from) : to ? Math.max(0, size - Number(to)) : 0;
  const end = from && to ? Math.min(size, Number(to) + 1) : size;
  const about = { "Content-Type": type, "Accept-Ranges": "bytes", "Content-Security-Policy": "default-src 'none'; sandbox" };
  const headers = new Headers({ ...PRIVATE, ...about });
  if (start >= end) {
    headers.set("Content-Range", `bytes */${size}`);
    return new Response(null, { status: 416, headers });
  }
  const it = await env.FILES.get(key, { range: { offset: start, length: end - start } });
  if (!it) return no(404);
  headers.set("Content-Length", String(end - start));
  if (isPart) headers.set("Content-Range", `bytes ${start}-${end - 1}/${size}`);
  return new Response(it.body, { status: isPart ? 206 : 200, headers });
}

/** `what` is the rest of the address. */
export async function phone(request: Request, env: Env, box: DurableObjectStub<Box>, what: string): Promise<Response> {
  const key = keyIn(request);
  // Nobody has to wake the cloud copy to hear that they aren't in.
  if (!key && !BEFORE.includes(what)) return no(401, { out: true });
  if (what.startsWith("file/")) {
    if (request.method !== "GET") return no(405);
    return file(request, env, box, what.slice("file/".length));
  }
  if (request.method !== "POST") return no(405);
  // Only this server's own page, and no other that the phone has open.
  if (request.headers.get("Origin") !== env.ADDRESS) return no(403);
  // Without a length it could be anything.
  if (!(Number(request.headers.get("Content-Length") ?? NaN) <= BIGGEST)) return no(413, { problem: "That's too big. Make it smaller." });
  let asked: object | null;
  if (what === "picture") {
    const said = Object.fromEntries(new URL(request.url).searchParams);
    asked = { ...said, picture: new Uint8Array(await request.arrayBuffer()) };
  } else {
    asked = await request.json<object | null>().catch(() => null);
  }
  if (typeof asked !== "object" || asked === null) return no(400, { problem: "Send what you want as JSON." });
  return answer(await box.phone({ what, key, asked }));
}
