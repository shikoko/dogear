import { useState } from "react";
import type { Listed } from "./api";
import { CopyButton } from "./CopyButton";
import { BinIcon } from "./icons";
import { EndPlan } from "./EndPlan";
import { inList, isWaiting } from "./lib/plans";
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
  onStep: (key: string) => void;
  onEnd: () => void;
  onDelete: () => void;
}

/** Which plan it is, then its branch and version, and under them a light for each step. */
export function PlanBar({ plan, notes, on, heads, ends, onStep, onEnd, onDelete }: Props) {
  const [asking, setAsking] = useState(false);
  const Name = heads ? "h1" : "b";
  const name = inList(plan).replaceAll("`", "");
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
        {plan.title && plan.branch && <code title={plan.branch}>{plan.branch}</code>}
        {plan.branch && <CopyButton key={plan.branch} text={plan.branch} what="the branch's name" />}
        <small>{[plan.version, when(plan.at)].filter(Boolean).join(", ")}</small>
      </div>
      {!isWaiting(plan) && <Lights plan={plan} notes={notes} on={on} onStep={onStep} />}
    </header>
  );
}
