import { type RefObject, useCallback, useRef } from "react";
import type { Listed, Status } from "../api";
import { keyOf } from "../lib/notes";
import { type Answer, ask, type Doing, type Look, sendPicture } from "./server";

/** A note whose answer you took back, and how long to wait for it. */
export interface Coming {
  listed: Listed;
  until: number;
}

/** A PC that's on takes a fixed note out of the cloud copy within seconds, and brings this one back a bit later. */
const COMES = 3 * 60_000;

export function withComing(look: Look, coming: Coming | null): Look {
  if (!look.seen || !coming || coming.listed.project !== look.project || Date.now() > coming.until) return look;
  const { notes } = look.seen;
  return notes.some((it) => keyOf(it) === keyOf(coming.listed)) ? look : { ...look, seen: { ...look.seen, notes: [coming.listed, ...notes] } };
}

interface Props {
  now: RefObject<{ look: Look | null; turn: number; coming: Coming | null }>;
  show: (look: Look | null) => void;
  refresh: () => Promise<Look | null>;
  outside: (is: "out" | "locked") => void;
  setProblem: (problem: string) => void;
}

/** How long to wait before it asks once more, if there was no answer. */
const AGAIN = [1000, 3000];
const wait = (long: number) => new Promise((done) => setTimeout(done, long));
const OFFLINE = "There's no internet, so it isn't sent yet. Try again.";

/** What you do: it shows right away, and the server hears of it. */
export function useDoing({ now, show, refresh, outside, setProblem }: Props) {
  const last = useRef<Promise<unknown>>(Promise.resolve());

  /** Sends one thing after the other, and gives why it can't be done. Without an answer it asks again, and the server knows
   *  by `once` that it's the same thing. */
  const send = useCallback(
    async <T,>(one: (once: string) => Promise<Answer<T>>): Promise<Answer<T>> => {
      const once = crypto.randomUUID();
      const sent = last.current.then(async () => {
        // Whatever is asked now is from before this.
        now.current.turn += 1;
        let answer = await one(once);
        for (const long of AGAIN) {
          if (answer.is !== "offline") break;
          await wait(long);
          answer = await one(once);
        }
        now.current.turn += 1;
        return answer;
      });
      last.current = sent.catch(() => {});
      const answer = await sent;
      if (answer.is === "out" || answer.is === "locked") outside(answer.is);
      return answer;
    },
    [now, outside],
  );

  const act = <T = object,>(project: string, doing: Doing) => send<T>((once) => ask<T>("do", { project, once, ...doing }));
  const why = (answer: Answer<unknown>) => (answer.is === "no" ? answer.why : answer.is === "offline" ? OFFLINE : "");

  /** Changes what shows, until the server says how it is. */
  function here(change: (notes: Listed[]) => Listed[]) {
    const { look } = now.current;
    // The server's stamp is from before, so it tells everything again.
    if (look?.seen) show({ ...look, stamp: "", seen: { ...look.seen, notes: change(look.seen.notes) } });
  }
  const stands = (listed: Listed, status: Status) =>
    here((notes) => notes.map((it) => (keyOf(it) === keyOf(listed) ? { ...it, note: { ...it.note, status } } : it)));

  return {
    /** You say that it's fixed. You can go on meanwhile. False if it couldn't be sent, so it waits for you again. */
    fixed: async (listed: Listed): Promise<boolean> => {
      now.current.coming = null;
      stands(listed, "fixed");
      const problem = why(await act(listed.project, { what: "fixed", id: listed.id, fix: listed.note.fix }));
      if (problem) stands(listed, listed.note.status);
      setProblem(problem);
      await refresh();
      return !problem;
    },
    /** It isn't. Gives why that couldn't be sent, so that what you typed stays. */
    stillWrong: async (listed: Listed, text: string): Promise<string> => {
      const answer = await act(listed.project, { what: "still-wrong", id: listed.id, fix: listed.note.fix, text });
      if (answer.is === "said") stands(listed, "claude");
      void refresh();
      return why(answer);
    },
    /** Takes back either of them. `listed` is how the note was. */
    takeBack: async (listed: Listed) => {
      here((notes) => (notes.some((it) => keyOf(it) === keyOf(listed)) ? notes.map((it) => (keyOf(it) === keyOf(listed) ? listed : it)) : [listed, ...notes]));
      now.current.coming = { listed, until: Date.now() + COMES };
      const problem = why(await act(listed.project, { what: "take-back", id: listed.id }));
      if (problem) now.current.coming = null;
      setProblem(problem);
      await refresh();
    },
    /** Makes a note. Gives its id, or why it can't be. */
    note: async (project: string, text: string) => {
      const answer = await act<{ id: string }>(project, { what: "note", text, at: inThisZone(new Date()) });
      void refresh();
      return answer;
    },
    /** Gives why it couldn't be sent. */
    picture: async (project: string, id: string, picture: Blob): Promise<string> => {
      const answer = await send((once) => sendPicture(project, id, once, picture));
      void refresh();
      return why(answer);
    },
    /** You opened a page of the wiki. If nobody hears of it, it's only new for longer. */
    opened: async (project: string, name: string) => {
      const answer = await act(project, { what: "page", name });
      if (answer.is === "said") await refresh();
    },
    why,
  };
}

/** The time where you are, as RFC 3339 has it. A note's name begins with it. */
function inThisZone(date: Date): string {
  const two = (number: number) => String(number).padStart(2, "0");
  const ahead = -date.getTimezoneOffset();
  const [hours, minutes] = [Math.floor(Math.abs(ahead) / 60), Math.abs(ahead) % 60].map(two);
  const here = new Date(date.getTime() + ahead * 60_000).toISOString().slice(0, 19);
  return `${here}${ahead < 0 ? "-" : "+"}${hours}:${minutes}`;
}
