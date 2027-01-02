import { useCallback, useEffect, useRef, useState } from "react";
import * as api from "./phonesApi";

/** How often it's asked again: when an iPhone was there last isn't news, but whether it's in now is. */
const EVERY = 30_000;
const WHILE_SHOWN = 2_500;

/** The iPhones that are let in to a cloud copy. Nothing is asked without one: `at` is null then. */
export function usePhones(at: string | null) {
  const [now, setNow] = useState<api.Phones | null>(null);
  const [code, setCode] = useState<api.ToScan | null>(null);
  const [problem, setProblem] = useState("");
  /** What's said of another cloud copy, or from before something was done, is too late. */
  const turn = useRef(0);

  const load = useCallback(async () => {
    if (at === null) return;
    const its = ++turn.current;
    const there = await api.phones(at);
    if (its !== turn.current) return;
    setNow(there);
    setProblem("");
    // It was used, or it's too old.
    if (!there.waits) setCode(null);
  }, [at]);

  useEffect(() => {
    turn.current++;
    setNow(null);
    setCode(null);
    setProblem("");
  }, [at]);

  useEffect(() => {
    const look = () => void load().catch((why: unknown) => setProblem(String(why)));
    look();
    const timer = setInterval(look, code ? WHILE_SHOWN : EVERY);
    return () => clearInterval(timer);
  }, [load, code]);

  /** Does it, and shows how things are after. */
  async function ask(asked: Promise<unknown>) {
    let failed = "";
    turn.current++;
    await asked.catch((why: unknown) => (failed = String(why)));
    setProblem(failed);
    if (!failed) await load().catch((why: unknown) => setProblem(String(why)));
  }

  return {
    now,
    code,
    problem,
    show: () => at !== null && ask(api.phoneCode(at).then(setCode)),
    hide: () => at !== null && ask(api.hidePhoneCode(at).then(() => setCode(null))),
    remove: async (phone: number) => at !== null && ask(api.removePhone(at, phone)),
  };
}

export type PhonesNow = ReturnType<typeof usePhones>;
