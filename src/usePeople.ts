import { useCallback, useEffect, useState } from "react";
import { onCloudCopy } from "./cloudApi";
import * as api from "./peopleApi";

/** How often it's read again without news: when someone was there last isn't any. */
const EVERY = 30_000;

const NOBODY: api.People = { called: "", canShare: false, projects: [], out: [] };

/** The people in the shared projects, and the invitation you've opened, read again whenever something changed. */
export function usePeople() {
  const [now, setNow] = useState(NOBODY);
  const [invitation, setInvitation] = useState<api.Invitation | null>(null);
  const [problem, setProblem] = useState("");

  const load = useCallback(async () => {
    const [now, invitation] = await Promise.all([api.people(), api.invitation()]);
    setNow(now ?? NOBODY);
    setInvitation(invitation);
  }, []);
  useEffect(() => {
    const look = () => void load().catch((reason: unknown) => setProblem(String(reason)));
    look();
    // Whether you can share a project depends on your cloud copy.
    const listening = [api.onPeople(look), onCloudCopy(look)];
    const timer = setInterval(look, EVERY);
    return () => {
      clearInterval(timer);
      listening.forEach((it) => void it.then((stop) => stop()));
    };
  }, [load]);

  /** Does it, and shows how things are after. True if it worked. */
  const ask = useCallback(
    async (asked: Promise<unknown>): Promise<boolean> => {
      let failed = "";
      await asked.catch((reason: unknown) => (failed = String(reason)));
      setProblem(failed);
      await load();
      return !failed;
    },
    [load],
  );

  return { now, invitation, problem, ask };
}

export type PeopleNow = ReturnType<typeof usePeople>;
