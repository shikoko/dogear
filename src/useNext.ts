import { useEffect, useState } from "react";
import { type Plan, planAfter } from "./planApi";

/** What to go on with after this plan, in the small box. Null if there's nothing else to test now, and undefined until that's
 *  known: every plan has to be read for it, and the box doesn't wait for that. Only asks if `isOver`. */
export function useNext(plan: Plan, isOver: boolean): Plan | null | undefined {
  const [next, setNext] = useState<Plan | null>();
  // The plan is another object each time the box reads it, and then the others may have changed too.
  useEffect(() => {
    if (!isOver) return;
    let gone = false;
    planAfter(plan).then(
      (found) => !gone && setNext(found),
      () => {},
    );
    return () => void (gone = true);
  }, [plan, isOver]);
  return isOver ? next : undefined;
}
