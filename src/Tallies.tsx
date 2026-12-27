import { StepDots } from "./dots";
import { tally } from "./lib/plans";
import type { Plan } from "./planApi";
import { Tile } from "./Tile";

/** The tiles with how many of a plan's steps have each answer. */
export function Tallies({ plan }: { plan: Plan }) {
  const { done, wrong, skipped, open } = tally(plan);
  return (
    <>
      <Tile picture={<StepDots kind="done" />} name="Done" colour="is-done" count={done} />
      <Tile picture={<StepDots kind="wrong" />} name="Wrong" colour="is-wrong" count={wrong} />
      {skipped > 0 && <Tile picture={<StepDots kind="skipped" />} name="Skipped" colour="is-skipped" count={skipped} />}
      {open > 0 && <Tile picture={<StepDots kind="open" />} name="Not tested" count={open} />}
    </>
  );
}
