import { useEffect, useEffectEvent, useState } from "react";
import type { Listed } from "./api";
import { CopyResults, Steer } from "./AnswerBar";
import { BigPicture } from "./BigPicture";
import { EndPlan } from "./EndPlan";
import { alongWith, isGoing, isTold, left, tally, waitsForOthers } from "./lib/plans";
import type { Plan } from "./planApi";
import { PlanTiles } from "./PlanTiles";
import { NotesAlong } from "./SoFar";
import { useKeys } from "./useKeys";
import { Wall } from "./Wall";
import { StillAtIt } from "./WhoTests";
import "./styles/pixel-button.css";
import "./styles/panels.css";
import "./styles/home.css";
import "./styles/plan-ends.css";

/** How long it stays once there's nothing left to do here, in milliseconds. The button fills for as long (plan-ends.css). */
export const STAYS = 5000;

interface Props {
  plan: Plan;
  /** The project's. */
  notes: Listed[];
  /** The plan to go on with. Home if there's none. */
  next: Plan | undefined;
  /** What it says if there's none. */
  none: string;
  /** You just answered the last step, so the tick draws itself. */
  fresh: boolean;
  /** The results were copied, and nothing changed since. */
  copied: boolean;
  onCopy: () => void;
  onNext: () => void;
  onEnd: () => void;
  onBack: (() => void) | undefined;
  onNote: (note: Listed) => void;
  /** Back to the steps that you didn't all agree on, if there are any. */
  onSettle: (() => void) | undefined;
}

/** The end of a plan: a tick, how it went, and the results to copy. Then it goes on to the next plan by itself. */
export function PlanEnd({ plan, notes, next, none, fresh, copied, onCopy, onNext, onEnd, onBack, onNote, onSettle }: Props) {
  const told = isTold(plan);
  /** The others aren't finished, so there's nothing left for you to do here. */
  const waits = waitsForOthers(plan) && !plan.ended;
  const goesOn = told || waits;
  const [going, setGoing] = useGoingOn(told, onNext);
  // Until Claude has the results, copying them is what's left to do.
  useKeys({ enter: goesOn ? onNext : onCopy });

  const { done, wrong, skipped } = tally(plan);
  const whole = left(plan) === 0;
  const says = () => {
    if (copied) return "The results are copied. Paste them to Claude.";
    if (!told) return "Copy the results, and paste them to Claude.";
    return done + wrong + skipped > 0 ? "Claude has the results." : "You didn't test anything in it.";
  };
  return (
    <main className="home plan-end">
      <BigPicture
        behind={<Wall shows={whole ? "tick" : "dash"} draws={whole && fresh} dog={whole} />}
        title={waits ? "You're done with this one" : whole ? "That's the whole plan" : "You ended this plan"}
        words={waits && !copied ? <StillAtIt plan={plan} /> : says()}
      >
        <div className="actions">
          {!waits && <CopyResults says="Copy the results" main={!told} copied={copied} onCopy={onCopy} />}
          {(waits || !isGoing(plan)) && (
            <button
              type="button"
              className={`pixel${goesOn ? " accent" : ""}${going ? " going" : ""}`}
              title={next?.title}
              aria-keyshortcuts={goesOn ? "Enter" : undefined}
              onClick={onNext}
            >
              <span className="caps">{next?.part && !next.round ? `Go to part ${next.part.number}` : next ? "Go to the next plan" : "Go Home"}</span>
              {goesOn && <kbd aria-hidden="true">Enter</kbd>}
            </button>
          )}
          {waits && <CopyResults says="Copy results so far" main={false} copied={copied} onCopy={onCopy} />}
          {onSettle && (
            <button type="button" className="quiet" onClick={onSettle}>
              See what you chose
            </button>
          )}
          {going && (
            <button type="button" className="quiet" onClick={() => setGoing(false)}>
              Stay here
            </button>
          )}
          {!plan.ended && <EndPlan plan={plan} onEnd={onEnd} />}
          <span className="tail">
            <Steer onBack={onBack} onNext={undefined} />
          </span>
        </div>
      </BigPicture>
      <PlanTiles plan={plan} next={next} none={none} onNext={onNext} />
      {alongWith(plan, notes).length > 0 && (
        <section className="panel">
          <h2>These notes go along</h2>
          <NotesAlong plan={plan} notes={notes} onNote={onNote} />
        </section>
      )}
    </main>
  );
}

/** Goes on after a while, once you copied the results here. A plan that you open again stays. */
function useGoingOn(told: boolean, onNext: () => void) {
  const [was, setWas] = useState(told);
  const [going, setGoing] = useState(false);
  if (told !== was) {
    setWas(told);
    setGoing(told);
  }
  const goOn = useEffectEvent(onNext);
  useEffect(() => {
    if (!going) return;
    const timer = setTimeout(() => goOn(), STAYS);
    return () => clearTimeout(timer);
  }, [going]);
  return [going, setGoing] as const;
}
