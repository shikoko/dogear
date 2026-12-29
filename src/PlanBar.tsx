import { useState } from "react";
import { CopyButton } from "./CopyButton";
import { BinIcon } from "./icons";
import { EndPlan } from "./EndPlan";
import { inList, isWaiting, nameOf } from "./lib/plans";
import { placeIn, type Round } from "./lib/rounds";
import { Lights } from "./Lights";
import { when } from "./lib/notes";
import type { Plan } from "./planApi";

interface Props {
  plan: Plan;
  /** The key of the step that's open. */
  on: string;
  /** Its name is what the page is about, and not a step's words. */
  heads: boolean;
  /** The button to end it goes here. */
  ends: boolean;
  /** The round it's in, if it's in one. */
  round?: Round | undefined;
  onRound?: ((round: Round) => void) | undefined;
  onStep: (key: string) => void;
  onEnd: () => void;
  /** Lets the others go on with it, if you're on it. */
  onHandBack?: (() => void) | undefined;
  /** Not for one that somebody else is on. */
  onDelete: (() => void) | undefined;
}

/** Which plan it is, then its branch and version, and under them a light for each step. */
export function PlanBar({ plan, on, heads, ends, round, onRound, onStep, onEnd, onHandBack, onDelete }: Props) {
  const [asking, setAsking] = useState(false);
  const Name = heads ? "h1" : "b";
  // Its place in a round is on the next line.
  const name = (round ? nameOf(plan) : inList(plan)).replaceAll("`", "");
  return (
    <header className="plan-bar">
      <div className="branch">
        <Name title={name}>{name}</Name>
        {!asking && onHandBack && (
          <button type="button" className="quiet" title="Then the others can go on with it. Your answers stay" onClick={onHandBack}>
            Hand it back
          </button>
        )}
        {!asking && ends && <EndPlan plan={plan} onEnd={onEnd} />}
        {asking && onDelete ? (
          <>
            <button type="button" onClick={onDelete}>
              Move it to the Recycle Bin
            </button>
            <button type="button" className="quiet" onClick={() => setAsking(false)}>
              Keep it
            </button>
          </>
        ) : onDelete ? (
          <button
            type="button"
            className="quiet"
            title="Move this plan to the Recycle Bin"
            aria-label="Move this plan to the Recycle Bin"
            onClick={() => setAsking(true)}
          >
            <BinIcon />
          </button>
        ) : null}
      </div>
      <div className="branch about">
        {round && (
          <button type="button" className="quiet in-round" title="See the whole round" onClick={() => onRound?.(round)}>
            {placeIn(round, plan)}
          </button>
        )}
        {plan.title && plan.branch && <code title={plan.branch}>{plan.branch}</code>}
        {plan.branch && <CopyButton key={plan.branch} text={plan.branch} what="the branch's name" />}
        <small>{[plan.version, when(plan.at)].filter(Boolean).join(", ")}</small>
      </div>
      {!isWaiting(plan) && <Lights plan={plan} on={on} onStep={onStep} />}
    </header>
  );
}
