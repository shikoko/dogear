import { useCallback, useEffect, useRef, useState } from "react";
import { forgetDrafts } from "./drafts";
import { hasFaceId, turnOn, unlock } from "./faceId";
import { type Answer, ask, isOldPage, type Look } from "./server";
import { type Coming, useDoing, withComing } from "./useDoing";

/** What's in front of Dogear: nothing yet, how to put it on the Home Screen, what anybody else sees, Face ID, or the
 *  question whether to turn that on. `stuck` is without the internet or the server, and with nothing to show. */
export type Door = "starting" | "safari" | "private" | "locked" | "offer" | "stuck" | "in";

/** How often it looks whether something changed, while you look at it. */
const EVERY = 30_000;
/** With Face ID on, it's asked after this long. The server counts for itself. */
const AWAY = 5 * 60_000;
/** Says that this iPhone was let in once, so that it can tell you if it's taken out. */
const WAS_IN = "was-in";

const codeIn = (address: string) => /^#([0-9a-f]{32})$/.exec(address)?.[1];
/** It was opened from the Home Screen. Only Safari on an iPhone has `standalone`. */
const isOnHomeScreen = () => window.matchMedia("(display-mode: standalone)").matches || ("standalone" in navigator && navigator.standalone === true);

/** Whether this iPhone is in, and everything that's in the project you look at. None of it is kept when you close it. */
export function usePhone() {
  const [door, setDoor] = useState<Door>("starting");
  const [wasIn, setWasIn] = useState(() => localStorage.getItem(WAS_IN) !== null);
  /** At the door, or about something that couldn't be done. */
  const [problem, setProblem] = useState("");
  const [look, setLook] = useState<Look | null>(null);
  /** When the server last said how things are, if it can't be reached now. */
  const [cutOff, setCutOff] = useState<Date | null>(null);
  const now = useRef<{ look: Look | null; at: Date; turn: number; coming: Coming | null }>({ look, at: new Date(), turn: 0, coming: null });

  const show = useCallback((next: Look | null) => {
    now.current.look = next;
    setLook(next);
  }, []);

  /** The server doesn't tell this iPhone anything now. */
  const outside = useCallback(
    (is: "out" | "locked") => {
      show(null);
      setCutOff(null);
      setProblem("");
      if (is === "out") forgetDrafts();
      setDoor(is === "out" ? "private" : "locked");
    },
    [show],
  );

  /** Shows what the server said about how things are. */
  const hear = useCallback(
    (answer: Answer<Look | { same: true }>): Look | null => {
      if (answer.is === "said") {
        now.current.at = new Date();
        setCutOff(null);
        if (!("same" in answer.said)) show(withComing(answer.said, now.current.coming));
        return now.current.look;
      }
      if (answer.is === "out" || answer.is === "locked") outside(answer.is);
      else if (now.current.look) setCutOff(now.current.at);
      else {
        setProblem(answer.is === "no" ? answer.why : "");
        setDoor("stuck");
      }
      return null;
    },
    [outside, show],
  );

  /** Asks how things are. Without `project` it's the one that shows. */
  const refresh = useCallback(
    async (project?: string): Promise<Look | null> => {
      const turn = ++now.current.turn;
      const before = now.current.look;
      const wanted = project ?? before?.project;
      const asked = { ...(wanted && { project: wanted }), ...(before && !project && { stamp: before.stamp }) };
      const answer = await ask<Look | { same: true }>("look", asked);
      // Something else was asked since, or done.
      return turn === now.current.turn ? hear(answer) : now.current.look;
    },
    [hear],
  );

  /** It's let in, so it shows what there is, or first asks about Face ID. */
  const goIn = useCallback(
    async (there: Look | null, isNew = false) => {
      if (!there) return;
      localStorage.setItem(WAS_IN, "yes");
      setWasIn(true);
      setProblem("");
      setDoor(isNew && !there.me.locks && (await hasFaceId()) ? "offer" : "in");
    },
    [],
  );

  const letIn = useCallback(
    async (shown: { code: string } | { letters: string }) => {
      const answer = await ask("in", shown);
      if (answer.is !== "said") {
        setDoor("private");
        setProblem(answer.is === "no" ? answer.why : answer.is === "offline" ? "There's no internet. Try again." : "");
        return;
      }
      await goIn(await refresh(), true);
    },
    [goIn, refresh],
  );

  const begin = useCallback(async () => {
    const code = codeIn(location.hash);
    if (code && !isOnHomeScreen()) {
      setDoor("safari");
      // The PC says that it was scanned. Nobody is let in yet.
      return void (await ask("scanned", { code }));
    }
    const answer = await ask<Look>("look");
    if (answer.is !== "out") return goIn(hear(answer));
    // The address on the Home Screen always has the code, and it only works once.
    if (code && localStorage.getItem(WAS_IN) === null) return letIn({ code });
    outside("out");
  }, [goIn, hear, letIn, outside]);

  const began = useRef(false);
  useEffect(() => {
    if (began.current) return;
    began.current = true;
    void begin();
  }, [begin]);

  useEffect(() => {
    let left = 0;
    const isStuck = door === "stuck";
    function onVisible() {
      if (document.visibilityState === "hidden") {
        left = Date.now();
        return;
      }
      const wasLong = left > 0 && Date.now() - left > AWAY;
      // What's new in the page comes while you aren't in the middle of something.
      if (isOldPage() && wasLong) return location.reload();
      if (now.current.look?.me.locks && wasLong) return outside("locked");
      if (door === "in") void refresh();
      if (isStuck) void begin();
    }
    const again = () => document.visibilityState === "visible" && (door === "in" ? void refresh() : isStuck && void begin());
    const timer = setInterval(() => door === "in" && again(), EVERY);
    document.addEventListener("visibilitychange", onVisible);
    window.addEventListener("online", again);
    return () => {
      clearInterval(timer);
      document.removeEventListener("visibilitychange", onVisible);
      window.removeEventListener("online", again);
    };
  }, [door, begin, refresh, outside]);

  /** Something with Face ID. True if it worked. */
  const withFaceId = async (asked: Promise<Answer<object>>): Promise<boolean> => {
    setProblem("");
    const answer = await asked;
    if (answer.is === "out" || answer.is === "locked") outside(answer.is);
    if (answer.is === "no") setProblem(answer.why);
    if (answer.is === "offline") setProblem("There's no internet. Try again.");
    return answer.is === "said";
  };
  const doing = useDoing({ now, show, refresh, outside, setProblem });

  return {
    door,
    wasIn,
    problem,
    onRead: () => setProblem(""),
    look,
    cutOff,
    letIn,
    begin,
    notNow: () => {
      setProblem("");
      setDoor("in");
    },
    /** Another project. */
    choose: (project: string) => void refresh(project),
    unlock: async () => void ((await withFaceId(unlock())) && (await goIn(await refresh()))),
    /** Turns Face ID on or off. */
    lock: async (on: boolean) => {
      if (!(await withFaceId(on ? turnOn() : ask("lock-off")))) return;
      setDoor("in");
      await refresh();
    },
    /** Takes this iPhone out. */
    leave: async () => {
      const answer = await ask("out");
      if (answer.is === "said" || answer.is === "out") outside("out");
      else setProblem("There's no internet, so it's still in. Try again.");
    },
    ...doing,
  };
}

export type PhoneNow = ReturnType<typeof usePhone>;
