import { PartDots, StepDots, ThereDots } from "./dots";
import { titleOf } from "./lib/plans";
import { byHand, type Does, partedAt } from "./lib/testRun";
import type { Step } from "./planApi";
import { Words } from "./Words";

interface Props {
  step: Step;
  app: string;
  does: Does;
}

/** A step before the run: everything it gives to the app there, and what's yours to do. */
export function ToRunRow({ step, app, does }: Props) {
  const { does: gives, left } = partedAt(step, does);
  const isSkipped = gives.length === 0;
  const hands = byHand(step, does);
  return (
    <li className={isSkipped ? "is-skipped" : undefined}>
      {isSkipped ? <StepDots kind="skipped" small /> : <PartDots kind="do" small />}
      <div>
        <p>
          <Words text={titleOf(step)} />
        </p>
        {!isSkipped && hands.length > 0 && (
          <small className="is-yours">
            <Words text={`Yours: ${hands.join(", ")}`} />
          </small>
        )}
        {left.length > 0 && <NotRun app={app} commands={left} />}
      </div>
      <div className="gives">
        {gives.map(({ command, place, should }, index) =>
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

/** Why some commands are left out. */
export const NotRun = ({ app, commands }: { app: string; commands: string[] }) => (
  <small>
    {app} doesn&apos;t run <Words text={commands.map((command) => `\`${command}\``).join(" or ")} /> for Dogear.
  </small>
);
