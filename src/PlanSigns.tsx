import { LockDots, PartDots, StepDots } from "./dots";
import type { Plan } from "./planApi";

/** An hourglass, for a plan that Claude says isn't ready. */
export const Waits = ({ plan }: { plan: Plan }) => (
  <span title={`Not ready yet: ${plan.notReady}`}>
    <PartDots kind="wait" small />
  </span>
);

/** A lock, for a plan that somebody else is on. */
export const Locked = ({ plan }: { plan: Plan }) => (
  <span title={`${plan.held?.name} is on it`}>
    <LockDots small />
  </span>
);

/** For a plan or a round that's over. */
export const Over = ({ whole }: { whole: boolean }) => (
  <span title={whole ? "Finished" : "You ended it"}>
    <StepDots kind={whole ? "done" : "skipped"} small />
  </span>
);
