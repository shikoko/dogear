import { PartDots, StepDots, ThereDots } from "./dots";
import { titleOf } from "./lib/plans";
import { byHand, toDoAt } from "./lib/testRun";
import type { Step } from "./planApi";
import { Words } from "./Words";

/** A step before the run: everything it gives to the app there, or that it needs your hands. */
export function ToRunRow({ step }: { step: Step }) {
  const [all, hands] = [toDoAt(step), byHand(step)];
  const isSkipped = all.length === 0;
  return (
    <li className={isSkipped ? "is-skipped" : undefined}>
      {isSkipped ? <StepDots kind="skipped" small /> : <PartDots kind="do" small />}
      <div>
        <p>
          <Words text={titleOf(step)} />
        </p>
        {!isSkipped && hands.length > 0 && <small>It leaves out: {hands.join(", ")}</small>}
      </div>
      <div className="gives">
        {isSkipped && <small>Needs your hands</small>}
        {all.map(({ command, place, should }, index) =>
          place ? (
            <span className="chip" key={index}>
              <ThereDots /> Goes there
            </span>
          ) : (
            <span className="chip" key={index}>
              <code>{command}</code>
              {should && <small>should say {should}</small>}
            </span>
          ),
        )}
      </div>
    </li>
  );
}
