import { useRef, useState } from "react";
import { checkInApp, type Compared, runInApp } from "./api";
import { copyText } from "./lib/clipboard";
import type { Numbered } from "./lib/numbers";
import { Refused } from "./lib/refused";
import { toTake } from "./lib/shots";
import { goThere, says, type Way } from "./lib/there";
import { backToApp, type Picture } from "./planApi";
import type { Been } from "./useBeen";

/** The app is running the command, it ran it, or the command is what you copied last. For a place: you're on the way, or
 * you've been there. For a picture: it's being taken, or there is one. */
export type Went = "running" | "worked" | "copied";

/** What a command's button says then. */
export const SAID: Record<Went, (text: string) => string> = {
  running: (text) => `Running ${text}`,
  worked: (text) => `${text} worked`,
  copied: (text) => `Copied ${text}`,
};

/** The same for a place. */
export const THERE: Record<Went, (way: Way) => string> = {
  running: () => "Going there",
  worked: (way) => `${says(way)} again`,
  copied: () => "Copied",
};

/** The same for a picture. */
export const TAKE: Record<Went, string> = { running: "Taking picture", worked: "Take picture again", copied: "" };

/** Why the app wouldn't, and that you can do it yourself. */
const toPaste = (why: string) => `${why}${/[.!?…]$/.test(why) ? "" : "."} The command is copied, so you can paste it.`;

/** The step's pictures, by the numbers they were taken after, and what takes one more. It says whether that worked. */
export interface Camera {
  shots: Picture[][];
  take: (key: number) => Promise<boolean>;
}

export interface Numbers {
  runs: (key: number) => boolean;
  went: (key: number) => Went | undefined;
  /** Why the app couldn't, until you press it again, and whether you can paste it. */
  why: (key: number) => string;
  /** What it should say, if the app's answer to it is checked, and what it said. */
  check: (key: number) => { should: string; said?: string; right?: boolean; waited?: number | undefined } | undefined;
  /** How to get there, if it's a place and not a command. */
  way: (key: number) => Way | undefined;
  /** The place that T goes to: the first one you haven't been to, or the first of all. Undefined if there are none. */
  next: number | undefined;
  /** What 0 does: the next one after the nine that have a number of their own. */
  more: number | undefined;
  /** `then` is for what's last in a step: once it worked, the small box closes. */
  press: (key: number, then?: () => void) => void;
  /** It takes a picture. */
  isPicture: (key: number) => boolean;
  /** The pictures from after it, and for 0 the ones from before anything. */
  shots: (key: number) => Picture[];
  /** What P takes a picture for: one that the plan asks for, or what you did last. */
  toTake: number;
  takeNext: () => void;
  taking: boolean;
  /** What one of them does first needs your yes. */
  asking: AskingAt | undefined;
}

/** The command with this number would start something over. */
export interface AskingAt {
  key: number;
  words: string;
  answer: (yes: boolean) => void;
}

/** Runs it as often as its line says, and stops at the first time that the app refuses. */
async function runTimes(project: string, text: string, times = 1, sure = "") {
  for (let did = 0; did < times; did++) {
    try {
      await (sure ? runInApp(project, text, true) : runInApp(project, text));
    } catch (reason) {
      throw did > 0 && reason instanceof Refused ? new Refused(`It worked ${did === 1 ? "once" : `${did} times`}, and then: ${String(reason)}`) : reason;
    }
  }
}

/** The commands and places of a step, by their numbers in the small box. The box stays open, so that you can go on with the
 * next. In the notebook you click them. What the app doesn't do is copied, also if it only says so once it's asked: some
 * commands only work typed in its console. Only the small box has `onProblem`. */
export function useNumbers(project: string, all: Numbered[], been: Been, camera: Camera, onProblem?: (why: string) => void): Numbers {
  const [ran, setRan] = useState<Record<number, { went: Went | undefined; why: string; compared?: Compared | undefined }>>({});
  const [copied, setCopied] = useState(0);
  /** What a picture is being taken for. */
  const [taking, setTaking] = useState<number | null>(null);
  /** The one that waits for your yes, and its command: the step can have changed since. */
  const [asked, setAsked] = useState<Pick<Numbered, "text"> & { key: number }>();
  /** They run one after another, however quickly you press. */
  const before = useRef<Promise<void>>(Promise.resolve());
  /** The app wouldn't do one of them, and you can paste it. */
  const refused = useRef(false);
  const places = all.flatMap((it, index) => (it.way ? [index + 1] : []));

  const say = (key: number, went: Went | undefined, why = "", compared?: Compared) => setRan((now) => ({ ...now, [key]: { went, why, compared } }));

  async function run(key: number, { text, way, check, times, sure }: Numbered, then?: () => void) {
    try {
      const compared = check && (await checkInApp(project, text, check.should, check.at));
      if (!check) await (way ? goThere(way, !!onProblem && !then) : runTimes(project, text, times, sure));
      if (way) been.add(key, places);
      been.did(key);
      say(key, way ? undefined : "worked", "", compared);
      then?.();
    } catch (reason) {
      const why = String(reason);
      say(key, undefined, why);
      const copied = reason instanceof Refused && (await copyRefused(key, text));
      onProblem?.(copied ? toPaste(why) : why);
    }
  }

  /** Says whether it's copied. If it isn't, why the app wouldn't matters more. */
  async function copyRefused(key: number, text: string) {
    try {
      await copyText(text);
    } catch {
      return false;
    }
    setCopied(key);
    been.did(key);
    refused.current = true;
    return true;
  }

  /** The app has the keyboard, to paste the command there. The ones you pressed after it go first. */
  async function pasteRefused() {
    refused.current = false;
    await backToApp().catch((reason: unknown) => onProblem?.(String(reason)));
  }

  async function copy(key: number, { text, way }: Numbered, then?: () => void) {
    try {
      await copyText(text);
      setCopied(key);
      been.did(key);
      if (way) been.add(key, places);
      if (then) then();
      // Then the app has the keyboard, to paste it there.
      else if (onProblem) await backToApp();
    } catch (reason) {
      onProblem?.(String(reason));
    }
  }

  function inTurn(does: () => Promise<void>) {
    const turn: Promise<void> = before.current
      .then(does)
      .then(() => (onProblem && refused.current && before.current === turn ? pasteRefused() : undefined));
    before.current = turn;
  }

  /** The app shows what you did last by the time it's taken, as that goes first. */
  function take(which?: number) {
    if (taking !== null) return;
    onProblem?.("");
    setTaking(which ?? 0);
    inTurn(async () => {
      const key = which ?? toTake(all, been.last(), camera.shots);
      setTaking(key);
      try {
        if ((await camera.take(key)) && key > 0) been.did(key);
      } catch (reason) {
        onProblem?.(String(reason));
      }
      setTaking(null);
    });
  }

  function press(key: number, then?: () => void) {
    const command = all[key - 1];
    if (!command || ran[key]?.went === "running") return;
    if (command.picture) return take(key);
    onProblem?.("");
    if (!command.runs) {
      void copy(key, command, then);
      return;
    }
    if (command.sure) setAsked({ key, text: command.text });
    else start(key, command, then);
  }

  function start(key: number, command: Numbered, then?: () => void) {
    say(key, "running");
    inTurn(() => run(key, command, then));
  }

  const waits = asked && all[asked.key - 1];
  function asking(): AskingAt | undefined {
    if (!asked || !waits?.sure || waits.text !== asked.text) return undefined;
    const answer = (yes: boolean) => {
      setAsked(undefined);
      if (yes) start(asked.key, waits);
    };
    return { key: asked.key, words: waits.sure, answer };
  }

  const isPicture = (key: number) => all[key - 1]?.picture ?? false;
  const shots = (key: number) => camera.shots[key] ?? [];
  function went(key: number): Went | undefined {
    if (isPicture(key)) return taking === key ? "running" : shots(key).length > 0 ? "worked" : undefined;
    const { check, ran: inRun, live } = all[key - 1] ?? {};
    if (live) return live === "now" ? "running" : live === "done" && !inRun?.refused ? "worked" : undefined;
    const said = check?.kept || (inRun && !inRun.refused) ? "worked" : undefined;
    return ran[key]?.went ?? said ?? (copied === key ? "copied" : been.has(key) ? "worked" : undefined);
  }

  /** After the last one you did, and then the ones you went past. */
  function more(): number | undefined {
    const later = all.flatMap((_, index) => (index >= 9 ? [index + 1] : []));
    const left = later.filter((key) => !went(key));
    return left.find((key) => key > been.last()) ?? left[0] ?? later[0];
  }

  return {
    runs: (key) => all[key - 1]?.runs ?? false,
    went,
    why: (key) => {
      const why = ran[key]?.why ?? all[key - 1]?.ran?.refused ?? "";
      return why && copied === key ? toPaste(why) : why;
    },
    check: (key) => {
      const check = all[key - 1]?.check;
      const now = ran[key]?.compared;
      const { said, right } = now ?? check?.kept ?? {};
      // While it runs again, and once it couldn't, what it said before doesn't count.
      const isOver = ran[key]?.went === "running" || !!ran[key]?.why;
      return check && { should: check.should, ...(said !== undefined && right !== undefined && !isOver && { said, right, waited: now ? undefined : all[key - 1]?.ran?.waited }) };
    },
    way: (key) => all[key - 1]?.way,
    next: places.find((key) => !been.has(key)) ?? places[0],
    more: more(),
    press,
    isPicture,
    shots,
    toTake: toTake(all, been.last(), camera.shots),
    takeNext: () => take(),
    taking: taking !== null,
    asking: asking(),
  };
}
