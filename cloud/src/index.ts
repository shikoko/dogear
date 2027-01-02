// Dogear's cloud copy: your notes, for an AI that can't reach your computer. It runs in your own Cloudflare account, where
// Dogear puts it (src-tauri/copy). An AI comes in at /mcp once you've let it in, and Dogear itself at /dogear. The Dogears of
// the people you share a project with come in at /shared, as yours does for that project. The link of an invitation is a page
// at /join. Your iPhone, and theirs, comes in at /phone.
import { WorkerEntrypoint } from "cloudflare:workers";
import OAuthProvider from "@cloudflare/workers-oauth-provider";
import type { Box } from "./box";
import { consent } from "./consent";
import { type Env, hash, isRight, Refused } from "./env";
import { type About, joining } from "./join";
import { page } from "./page";
import { phone } from "./phone";

export { Box } from "./box";

const DAY = 24 * 60 * 60;

/** There's only one: everything in it is yours. */
const box = (env: Env): DurableObjectStub<Box> => env.BOX.get(env.BOX.idFromName("notes"));

const said = (problem: string, status: number) => Response.json({ problem }, { status });

/** The Model Context Protocol, one message in each request. There's nothing to listen to, so only POST means something. */
class Tools extends WorkerEntrypoint<Env, { by?: string }> {
  async fetch(request: Request) {
    if (request.method !== "POST") return new Response(null, { status: 405, headers: { Allow: "POST" } });
    const message: unknown = await request.json().catch(() => undefined);
    if (typeof message !== "object" || message === null || Array.isArray(message)) {
      const error = { code: -32600, message: "Send one JSON-RPC message." };
      return Response.json({ jsonrpc: "2.0", id: null, error }, { status: 400 });
    }
    const answer = await box(this.env).ask(message, this.ctx.props.by ?? "");
    return answer === null ? new Response(null, { status: 202 }) : Response.json(answer);
  }
}

/** What Dogear asks for. The name in the address is the name of what it wants done. */
async function dogear(request: Request, env: Env, what: string): Promise<Response> {
  const token = request.headers.get("Authorization")?.replace(/^Bearer /, "") ?? "";
  if (!(await isRight(token, env.DOGEAR_HASH))) return said("This isn't the Dogear that made the cloud copy.", 401);
  if (request.method !== "POST") return new Response(null, { status: 405 });
  const asked = await request.json<never>();
  const there = box(env);
  switch (what) {
    case "news":
      return Response.json(await there.news());
    case "have":
      return Response.json(await there.have());
    case "room":
      return Response.json(await there.room(asked));
    case "sent":
      return Response.json(await there.sent(asked));
    case "change":
      return Response.json(await there.change(asked));
    case "empty":
      return Response.json(await there.empty());
    default:
      return said("There's no such thing here. Dogear may be newer than its cloud copy.", 404);
  }
}

/** What anyone's Dogear asks of a project that's shared. An invitation is all that's needed to look at one. */
async function shared(request: Request, env: Env, what: string): Promise<Response> {
  if (request.method !== "POST") return new Response(null, { status: 405 });
  const secret = request.headers.get("Authorization")?.replace(/^Bearer /, "") ?? "";
  const asked: unknown = await request.json().catch(() => undefined);
  if (typeof asked !== "object" || asked === null) return said("Send what you want as JSON.", 400);
  const owner = await isRight(secret, env.DOGEAR_HASH);
  const answer = await box(env).share({ what, owner, secret, hash: await hash(secret), asked });
  if (answer === undefined) return said("There's no such thing here. Dogear may be newer than the cloud copy.", 404);
  return Response.json(answer);
}

/** The page of an invitation. */
async function invitation(env: Env, code: string): Promise<Response> {
  let about: About | undefined;
  try {
    about = await box(env).share({ what: "invitation", owner: false, secret: "", hash: "", asked: { code } });
  } catch (problem) {
    if (!isRefused(problem)) throw problem;
  }
  return joining(env.ADDRESS, code, about);
}

/** The kind of error is lost on the way from the cloud copy. */
const isRefused = (problem: unknown): problem is Error => problem instanceof Error && (problem instanceof Refused || problem.name === "Refused");

const everythingElse = {
  async fetch(request: Request, env: Env): Promise<Response> {
    const { pathname } = new URL(request.url);
    if (pathname === "/authorize") return consent(request, env);
    // The codes that an invitation can have, and nothing else.
    const code = /^\/join\/([0-9a-f]{32})$/.exec(pathname)?.[1];
    if (code) return invitation(env, code);
    const its = /^\/phone(?:\/(a\/.+))?$/.exec(pathname);
    if (its && request.method === "GET") return page(its[1]) ?? said("There's no such thing here.", 404);
    const [, who, what] = /^\/(dogear|shared|phone)\/(.+)$/.exec(pathname) ?? [];
    if (what) {
      const answer = who === "phone" ? phone(request, env, box(env), what) : (who === "dogear" ? dogear : shared)(request, env, what);
      return answer.catch((problem: unknown) => {
        if (isRefused(problem)) return said(problem.message, 409);
        console.error(problem);
        return said("Something went wrong in the cloud copy.", 500);
      });
    }
    return new Response("Nothing to see here.", { status: 404 });
  },
};

let provider: OAuthProvider<Env> | undefined;

export default {
  fetch(request: Request, env: Env, ctx: ExecutionContext) {
    provider ??= new OAuthProvider<Env>({
      apiRoute: "/mcp",
      apiHandler: Tools,
      defaultHandler: everythingElse,
      authorizeEndpoint: "/authorize",
      tokenEndpoint: "/token",
      clientRegistrationEndpoint: "/register",
      clientIdMetadataDocumentEnabled: true,
      resourceMetadata: { resource: `${env.ADDRESS}/mcp`, authorization_servers: [env.ADDRESS], resource_name: "Dogear" },
      // An AI that's used stays signed in.
      refreshTokenIdleTTL: 180 * DAY,
    });
    return provider.fetch(request, env, ctx);
  },
};
