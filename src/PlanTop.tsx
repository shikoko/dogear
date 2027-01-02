import { CopyForClaude } from "./CopyForClaude";
import { Crumb } from "./Crumb";
import { CopyDots, FilmDots, ListDots, PeopleDots, PlanDots, StepDots } from "./dots";
import { EndPlan } from "./EndPlan";
import { BinIcon } from "./icons";
import { aboutPlan } from "./lib/asking";
import { inList, isWaiting, nameOf, stepsOf } from "./lib/plans";
import { placeIn, type Round } from "./lib/rounds";
import { Lights } from "./Lights";
import { More } from "./More";
import type { Plan } from "./planApi";

interface Props {
  plan: Plan;
  /** The key of the step that's open. */
  on: string;
  /** Its name is what the page is about, and not a step's words. */
  heads: boolean;
  /** What copying the results is called now. */
  copies: string;
  /** The round it's in, if it's in one. */
  round?: Round | undefined;
  onRound?: ((round: Round) => void) | undefined;
  /** To its test run. Not for a plan that Dogear can do nothing of. */
  onRunPage?: (() => void) | undefined;
  /** Shows what Dogear will do of the step you're on, and how to start that. */
  onRunStep?: (() => void) | undefined;
  onStep: (key: string) => void;
  /** To the page with every step. Not while you're typing what's wrong, as that would be gone. */
  onSteps: (() => void) | undefined;
  onCopy: () => void;
  change: (asked: Promise<void>) => Promise<boolean>;
  /** Ends it, or goes on with one you ended. Not where that's beside the results already. */
  onEnd: (() => void) | undefined;
  /** Lets the others go on with it, if you're on it. */
  onHandBack?: (() => void) | undefined;
  /** Not for one that somebody else is on. */
  onDelete: (() => void) | undefined;
}

/** Over a plan: the way back, which plan it is, a light for each step, and what you seldom do with it. */
export function PlanTop({ plan, on, heads, copies, round, onRound, onRunPage, onRunStep, onStep, onSteps, onCopy, change, onEnd, onHandBack, onDelete }: Props) {
  const Name = heads ? "h1" : "b";
  const name = (round ? nameOf(plan) : inList(plan)).replaceAll("`", "");
  const hasSteps = !isWaiting(plan) && stepsOf(plan).length > 0;
  return (
    <Crumb title={<Name title={[name, round && placeIn(round, plan)].filter(Boolean).join("\n")}>{name}</Name>}>
      {hasSteps && <Lights plan={plan} on={on} onStep={onStep} />}
      {hasSteps && (
        <button type="button" className="quiet with-dots" title="Every step, with its answer" disabled={!onSteps} onClick={onSteps}>
          <ListDots /> <span className="caps">All steps</span>
        </button>
      )}
      <More>
        {hasSteps && (
          <button
            type="button"
            onClick={(event) => {
              // The menu stays open, as it says here that they're copied.
              event.stopPropagation();
              onCopy();
            }}
          >
            <CopyDots /> <span role="status">{copies}</span>
          </button>
        )}
        {!plan.unreadable && <CopyForClaude text={aboutPlan(plan)} what="plan" change={change} inMenu />}
        {onRunStep && (
          <button type="button" title="Dogear does this step in the app by itself, and films it. You see what it does first" onClick={onRunStep}>
            <FilmDots /> Run this step without you
          </button>
        )}
        {onRunPage && (
          <button type="button" title={plan.run ? undefined : "Dogear goes through it in the app by itself, and films each step. You see everything it will do first"} onClick={onRunPage}>
            <FilmDots /> {plan.run ? "See the test run" : "Run the whole plan without you"}
          </button>
        )}
        {round && onRound && (
          <button type="button" onClick={() => onRound(round)}>
            <PlanDots /> See the whole round
          </button>
        )}
        {onHandBack && (
          <button type="button" title="Then the others can go on with it. Your answers stay" onClick={onHandBack}>
            <PeopleDots /> Hand it back
          </button>
        )}
        {onEnd && <EndPlan plan={plan} picture={<StepDots kind={plan.ended ? "again" : "stop"} />} onEnd={onEnd} />}
        {onDelete && (
          <button type="button" onClick={onDelete}>
            <BinIcon /> Move to the Recycle Bin
          </button>
        )}
      </More>
    </Crumb>
  );
}
