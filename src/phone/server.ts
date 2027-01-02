// What the iPhone asks the cloud copy's server (cloud/src/phone.ts). Its key is in a cookie that this page can't read, and the
// browser sends it along.
import type { Listed } from "../api";
import type { Case } from "../caseApi";
import type { Person } from "../peopleApi";
import type { Plan } from "../planApi";
import type { Page } from "../wikiApi";

/** Everything there is to see in a project. */
export interface Seen {
  notes: Listed[];
  plans: Plan[];
  pages: Page[];
  cases: Case[];
}

export interface Look {
  me: {
    number: number;
    /** Empty if you never said what you're called. */
    name: string;
    /** Face ID is on. */
    locks: boolean;
    /** It's your own cloud copy. */
    isOwner: boolean;
  };
  projects: { project: string; name: string }[];
  /** The one that shows. Empty if there's none. */
  project: string;
  /** Another one if anything changed. */
  stamp: string;
  /** Whoever is in the project too, if it's shared. */
  people: Pick<Person, "number" | "name">[];
  seen: Seen | null;
}

/** What the phone can do with a project, by the names that Dogear's own code has for it (src-tauri/notes/src/phone.rs). */
export type Doing =
  | { what: "fixed"; id: string; fix: string }
  | { what: "still-wrong"; id: string; fix: string; text: string }
  | { what: "take-back"; id: string }
  | { what: "note"; text: string; at: string }
  | { what: "page"; name: string };

export type Answer<T> =
  | { is: "said"; said: T }
  /** This iPhone isn't let in, or was taken out. */
  | { is: "out" }
  /** It waits for Face ID. */
  | { is: "locked" }
  /** It can't be done, and why. */
  | { is: "no"; why: string }
  | { is: "offline" };

const SLOW = 30_000;
const WRONG = "Something went wrong in the cloud copy. Try again.";

/** The name of the page's code, which says whether it's the one the server has. */
const OWN = import.meta.url.split("/").at(-1) ?? "";
let isOld = false;
/** The server has a newer page than this one. */
export const isOldPage = () => isOld;

async function send<T>(what: string, body: Blob | string): Promise<Answer<T>> {
  let answer: Response;
  let said: unknown;
  try {
    answer = await fetch(`/phone/${what}`, { method: "POST", body, signal: AbortSignal.timeout(SLOW) });
    said = await answer.json().catch(() => null);
  } catch {
    return { is: "offline" };
  }
  const there = answer.headers.get("Dogear-Page");
  isOld = !!there && there !== OWN;
  if (answer.status === 401) return { is: "out" };
  if (answer.status === 423) return { is: "locked" };
  if (answer.ok && said !== null) return { is: "said", said: said as T };
  const { problem } = (said ?? {}) as { problem?: unknown };
  return { is: "no", why: typeof problem === "string" ? problem : WRONG };
}

export const ask = <T,>(what: string, asked: object = {}) => send<T>(what, JSON.stringify(asked));

/** The picture for a note that you made a moment ago. */
export const sendPicture = (project: string, id: string, once: string, picture: Blob) =>
  send<object>(`picture?${new URLSearchParams({ project, id, once })}`, picture);
