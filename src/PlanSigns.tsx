import { PartDots, StepDots } from "./dots";
import type { Plan } from "./planApi";

/** An hourglass, for a plan that Claude says isn't ready. */
export const Waits = ({ plan }: { plan: Plan }) => (
  <span title={`Not ready yet: ${plan.notReady}`}>
    <PartDots kind="wait" small />
  </span>
);

/** For a plan or a round that's over. */
export const Over = ({ whole }: { whole: boolean }) => (
  <span title={whole ? "Finished" : "You ended it"}>
    <StepDots kind={whole ? "done" : "skipped"} small />
  </span>
);
