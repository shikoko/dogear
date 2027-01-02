import { BoxKey } from "./BoxKey";
import { PartDots } from "./dots";
import { NoteArrows } from "./ItsNotes";
import { waitIn } from "./lib/live";
import { isAgain, onlyWait } from "./lib/plans";
import type { Plan, Step } from "./planApi";
import type { Live } from "./testRunApi";
import { WaitNow } from "./WaitNow";
import { Words } from "./Words";

interface Props {
  plan: Plan;
  step: Step | undefined;
  /** Which one it is, or what it is if it's no step. */
  place: string;
  /** What a test run does there right now. */
  live: Live | undefined;
  /** Dogear can do it by itself. */
  onAlone: (() => void) | undefined;
}

/** The first line of the small box: which step it is, how long it takes, and the key that has Dogear do it. */
export function StepBoxTop({ plan, step, place, live, onAlone }: Props) {
  const wait = step && onlyWait(step);
  const now = wait && waitIn(step, wait, live);
  return (
    <strong>
      <span>
        {place}
        {step && isAgain(plan, step) && <b>, again</b>}
      </span>
      {step && step.of > 1 && (
        <b className="turn">
          {step.of} notes <NoteArrows />
        </b>
      )}
      {wait && (
        <span className="takes">
          <PartDots kind="wait" small />
          {now && now !== "done" ? (
            <WaitNow wait={now} />
          ) : (
            <span>
              <Words text={wait.text} />
            </span>
          )}
          {now === "done" && <WaitNow wait={now} />}
        </span>
      )}
      {onAlone && <BoxKey name="A" words="Run without you" title="Dogear does the step by itself and films it. You see what it does first." onClick={onAlone} />}
    </strong>
  );
}
