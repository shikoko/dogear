import { By } from "./By";
import { Crumb } from "./Crumb";
import { Lights } from "./Lights";
import { Name } from "./Name";
import { isWaiting, keyOf, left, nameOf } from "./lib/plans";
import { testersOf } from "./lib/people";
import { doneIn, isDone, nextIn, type Round, stepsIn } from "./lib/rounds";
import type { Plan } from "./planApi";
import { Over, Waits } from "./PlanSigns";
import { useKeys } from "./useKeys";
import { MeantFor } from "./WhoTests";
import "./styles/pixel-button.css";
import "./styles/rounds.css";

/** As many names as there's room for. */
const SHOWN = 1;

interface Props {
  round: Round;
  /** On an iPhone it's only there to read, so there's nothing to go on with. */
  reads?: boolean;
  /** Opens the plan, at a step if you chose one. */
  onPlan: (plan: Plan, step?: string) => void;
}

/** Who has started it, did all of it, or is meant to. */
function WhoIsOn({ plan: { held }, plan }: { plan: Plan }) {
  const by = testersOf(plan);
  if (isDone(plan)) {
    return (
      <em className="did">
        {by.slice(0, SHOWN).map((it) => <By key={it} project={plan.project} by={it} />)}
        {by.length > SHOWN && <span>+{by.length - SHOWN}</span>}
      </em>
    );
  }
  return <em>{held ? <Name person={held} you={held.mine} locks={!held.mine} /> : <MeantFor plan={plan} />}</em>;
}

/** A round of testing: its plans in their order, and how far you are in each and in all of them. */
export function RoundPage({ round, reads = false, onPlan }: Props) {
  const next = nextIn(round);
  const steps = stepsIn(round);
  useKeys(next ? { enter: () => onPlan(next) } : null);
  return (
    <>
      <Crumb title={<h1 title={round.name}>{round.name}</h1>}>
        <small className="far">
          {doneIn(round)} of {round.plans.length} plans, {steps.done} of {steps.all} steps
        </small>
        {next && !reads && (
          <button type="button" className="pixel accent" title={nameOf(next)} aria-keyshortcuts="Enter" onClick={() => onPlan(next)}>
            <span className="caps">Go on</span>
            <kbd aria-hidden="true">Enter</kbd>
          </button>
        )}
      </Crumb>
      <main className="round-page">
        <ol>
          {round.plans.map((plan) => (
            <li key={keyOf(plan)} className={[plan === next && "next", isDone(plan) && "over"].filter(Boolean).join(" ")}>
              <button type="button" title={nameOf(plan)} onClick={() => onPlan(plan)}>
                <i>{plan.part?.number}</i>
                <b>{nameOf(plan).replaceAll("`", "")}</b>
                {isWaiting(plan) && <Waits plan={plan} />}
                {isDone(plan) && <Over whole={left(plan) === 0} />}
              </button>
              {plan.shared && <WhoIsOn plan={plan} />}
              {!isWaiting(plan) && <Lights plan={plan} on={plan === next ? plan.on : ""} onStep={(step) => onPlan(plan, step)} />}
            </li>
          ))}
        </ol>
      </main>
    </>
  );
}
