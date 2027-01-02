import { StepDots } from "./dots";

interface Props {
  title: string;
  on: boolean;
  onTick: () => void;
}

/** Ticks a test case, so that it's tested with the others that are. */
export const CaseTick = ({ title, on, onTick }: Props) => (
  <button type="button" className="case-tick" role="checkbox" aria-checked={on} aria-label={title} title={on ? "Take the tick away" : "Tick it, to test it with others"} onClick={onTick}>
    <StepDots kind={on ? "done" : "open"} />
  </button>
);
