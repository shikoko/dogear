import { useState } from "react";
import { keyOf } from "./lib/plans";
import { isGoing } from "./lib/testRun";
import type { Plan } from "./planApi";
import type { Spot } from "./usePlaces";
import { useWho } from "./useWho";

interface Props {
  plans: Plan[];
  /** What's showing. */
  at: Spot;
  /** To the films, or to the step if it's only one. */
  onShow: (plan: Plan) => void;
}

/** A test run ended while you were at another page of the notebook. */
export function RunOver({ plans, at, onShow }: Props) {
  const who = useWho();
  /** The plan whose run was going on. */
  const [was, setWas] = useState("");
  const isYours = (plan: Plan) => who(plan.project, plan.run?.by)?.you ?? true;
  const going = plans.find((plan) => isGoing(plan.run) && isYours(plan));
  const over = going ? undefined : plans.find((plan) => keyOf(plan) === was);
  const isThere = (at.is === "plan" || at.is === "run") && at.key === was;
  if (going && keyOf(going) !== was) setWas(keyOf(going));
  // You see it there, so it isn't news any more.
  if (was && !going && (isThere || !over)) setWas("");
  if (!over || isThere) return null;
  return (
    <div className="problem is-news" role="status">
      {over.run?.cut ? `The run of "${over.title}" stopped early.` : `The run of "${over.title}" is over.`}
      <span className="its-answers">
        <button type="button" className="quiet" onClick={() => onShow(over)}>
          See how it went
        </button>
        <button type="button" className="quiet" onClick={() => setWas("")}>
          Not now
        </button>
      </span>
    </div>
  );
}
