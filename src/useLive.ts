import { useEffect, useState } from "react";
import type { Plan } from "./planApi";
import { type Live, onRunLive, runLive } from "./testRunApi";

/** What a test run is doing, as long as it `isOn`. Of this plan, if there's one. */
export function useLive(isOn: boolean, plan?: Plan): Live | undefined {
  const [live, setLive] = useState<Live | null>(null);
  useEffect(() => {
    if (!isOn) return;
    let last = 0;
    const read = () => {
      const turn = ++last;
      // An answer that comes late is from before.
      void runLive().then((now) => turn === last && setLive(now));
    };
    read();
    const listening = onRunLive(read);
    return () => {
      last = -1;
      void listening.then((stop) => stop());
    };
  }, [isOn]);
  const isIts = !plan || (live?.project === plan.project && live.name === plan.name);
  return isOn && live && isIts ? live : undefined;
}
