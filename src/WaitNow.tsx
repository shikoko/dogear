import { StepDots } from "./dots";
import type { waitIn } from "./lib/live";
import { TimeLeft } from "./TimeLeft";
import "./styles/live-line.css";

/** Beside a step's wait while a test run does the step: how long it still takes, or that it's over. */
export function WaitNow({ wait }: { wait: ReturnType<typeof waitIn> }) {
  if (!wait) return null;
  return <span className="wait-now">{wait === "done" ? <StepDots kind="done" small /> : <TimeLeft until={wait.until} />}</span>;
}
