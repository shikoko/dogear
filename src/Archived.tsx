import { BigPicture } from "./BigPicture";
import { PlanDots } from "./dots";
import { keyOf, left, nameOf } from "./lib/plans";
import { doneIn, isRound, type Round } from "./lib/rounds";
import type { Plan } from "./planApi";
import { Tallies } from "./Tallies";
import { Tile } from "./Tile";
import { useKeys } from "./useKeys";
import { Wall } from "./Wall";
import "./styles/pixel-button.css";
import "./styles/panels.css";
import "./styles/home.css";
import "./styles/plan-ends.css";

interface Props {
  plan: Plan;
  /** The ones that replace it, if they're still there. */
  newer: (Plan | Round)[];
  onPlan: (plan: Plan) => void;
  onRound: ((round: Round) => void) | undefined;
  onPutBack: () => void;
}

/** A plan in the archive: what replaced it, how far it got, and putting it back in the list. */
export function Archived({ plan, newer, onPlan, onRound, onPutBack }: Props) {
  const [first] = newer;
  const isEmpty = plan.sections.every(({ steps }) => steps.length === 0);
  const says = plan.newer.length === 1 ? "A newer plan replaces it" : "Newer plans replace it";
  const open = (it: Plan | Round) => (isRound(it) ? onRound?.(it) : onPlan(it));
  useKeys(first ? { enter: () => open(first) } : null);
  return (
    <main className="home plan-end">
      <BigPicture
        behind={<Wall shows="plan" />}
        title="This plan is in the archive"
        words={isEmpty ? `${says}, and all its steps went there with your answers.` : `${says}. Everything in it is still here.`}
      >
        <div className="actions">
          {first && (
            <button type="button" className="pixel accent" aria-keyshortcuts="Enter" onClick={() => open(first)}>
              <span className="caps">{isRound(first) ? "Go to the round" : "Go to the new plan"}</span> <kbd aria-hidden="true">Enter</kbd>
            </button>
          )}
          {!isEmpty && (
            <button type="button" className="pixel" title="Put it back in the list of plans" onClick={onPutBack}>
              <span className="caps">Put it back</span>
            </button>
          )}
        </div>
      </BigPicture>
      <div className="tiles">
        <Tile picture={<PlanDots />} name="Replaced by">
          {newer.length === 0 && <p>{plan.newer.length === 1 ? "That plan isn't" : "Those plans aren't"} here any more.</p>}
          <ul className="parts">
            {newer.map((it) => (
              <li key={isRound(it) ? it.key : keyOf(it)}>
                <button type="button" className="quiet" title={isRound(it) ? it.name : nameOf(it)} onClick={() => open(it)}>
                  {isRound(it) ? it.name : nameOf(it).replaceAll("`", "")}
                </button>
                {isRound(it) ? (
                  <b title="Plans you're done with">
                    {doneIn(it)}/{it.plans.length}
                  </b>
                ) : (
                  <b title="Steps left">{left(it)}</b>
                )}
              </li>
            ))}
          </ul>
        </Tile>
        {!isEmpty && <Tallies plan={plan} />}
      </div>
    </main>
  );
}
