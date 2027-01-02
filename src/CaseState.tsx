import type { CaseState } from "./caseApi";
import { StepDots } from "./dots";
import { stateName } from "./lib/cases";
import "./styles/case-state.css";

const LIGHTS = { again: "again", failed: "wrong", never: "skipped", passed: "done" } as const;

/** The light for where a test case stands. */
export const CaseDots = ({ state, small = false }: { state: CaseState; small?: boolean }) => (
  <span className={`case-dots case-${state}`}>
    <StepDots kind={LIGHTS[state]} small={small} />
  </span>
);

/** The same with its word, over an open one. */
export const CaseLabel = ({ state }: { state: CaseState }) => (
  <span className={`status case-${state}`}>
    <StepDots kind={LIGHTS[state]} />
    <span className="caps">{stateName(state)}</span>
  </span>
);
