import { useState } from "react";
import type { Listed } from "./api";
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
  notes: Listed[];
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
  onDelete: () => void;
}

/** Which plan it is, then its branch and version, and under them a light for each step. */
export function PlanBar({ plan, notes, on, heads, ends, round, onRound, onStep, onEnd, onDelete }: Props) {
  const [asking, setAsking] = useState(false);
  const Name = heads ? "h1" : "b";
  // Its place in a round is on the next line.
  const name = (round ? nameOf(plan) : inList(plan)).replaceAll("`", "");
  return (
    <header className="plan-bar">
      <div className="branch">
        <Name title={name}>{name}</Name>
        {!asking && ends && <EndPlan plan={plan} onEnd={onEnd} />}
        {asking ? (
          <>
            <button type="button" onClick={onDelete}>
              Move it to the Recycle Bin
            </button>
            <button type="button" className="quiet" onClick={() => setAsking(false)}>
              Keep it
            </button>
          </>
        ) : (
          <button
            type="button"
            className="quiet"
            title="Move this plan to the Recycle Bin"
            aria-label="Move this plan to the Recycle Bin"
            onClick={() => setAsking(true)}
          >
            <BinIcon />
          </button>
        )}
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
      {!isWaiting(plan) && <Lights plan={plan} notes={notes} on={on} onStep={onStep} />}
    </header>
  );
}
