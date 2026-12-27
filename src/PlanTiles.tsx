import type { Listed } from "./api";
import { PlanDots } from "./dots";
import { inList } from "./lib/plans";
import { Lights } from "./Lights";
import type { Plan } from "./planApi";
import { Tallies } from "./Tallies";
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
      <Tallies plan={plan} />
    </div>
  );
}
