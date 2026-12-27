import type { Listed } from "./api";
import { PlanDots, StepDots } from "./dots";
import { inList, tally } from "./lib/plans";
import { Lights } from "./Lights";
import type { Plan } from "./planApi";
import { Tile } from "./Tile";

interface Props {
  plan: Plan;
  /** The project's. */
  notes: Listed[];
  /** The plan to go on with. */
  next: Plan | undefined;
  /** What it says if there's none. */
  none: string;
  onNext: () => void;
}

/** What comes after a plan, and how it went so far. */
export function PlanTiles({ plan, notes, next, none, onNext }: Props) {
  const { done, wrong, skipped, open } = tally(plan);
  return (
    <div className="tiles">
      <Tile className="plan-tile" picture={<PlanDots />} name="Next">
        {next ? (
          <>
            <h3 title={next.title}>{inList(next)}</h3>
            <Lights plan={next} notes={notes} on="" onStep={onNext} />
          </>
        ) : (
          <p>{none}</p>
        )}
      </Tile>
      <Tile picture={<StepDots kind="done" />} name="Done" colour="is-done" count={done} />
      <Tile picture={<StepDots kind="wrong" />} name="Wrong" colour="is-wrong" count={wrong} />
      {skipped > 0 && <Tile picture={<StepDots kind="skipped" />} name="Skipped" colour="is-skipped" count={skipped} />}
      {open > 0 && <Tile picture={<StepDots kind="open" />} name="Not tested" count={open} />}
    </div>
  );
}
