import { PlusIcon } from "./icons";
import { Folded } from "./Folded";
import { toChoose } from "./lib/each";
import { isApart, isGoing, isTaken, isWaiting, keyOf, left, inList, nameOf, waitsForOthers } from "./lib/plans";
import { doneIn, inRounds, isRound, lightsOf, type Round, stepsIn } from "./lib/rounds";
import { Lights } from "./Lights";
import { PlanDots } from "./dots";
import type { Plan } from "./planApi";
import { Locked, Over, Waits, Yours } from "./PlanSigns";
import { useNameOf } from "./useNameOf";
import { useScroll } from "./useScroll";
import "./styles/list-page.css";
import "./styles/page-top.css";
import "./styles/rounds.css";
import "./styles/plans-page.css";

interface Props {
  /** In the order to list them. */
  plans: Plan[];
  /** They're from more than one project, so each says which. */
  mixed: boolean;
  /** Opens the plan, at a step if you chose one. */
  onPlan: (plan: Plan, step?: string) => void;
  onRound: (round: Round) => void;
  /** Not on an iPhone. */
  onAdd?: () => void;
}

/** The test plans, with one row for all the plans of a round. Folded under them are the finished ones, and the archive with
    the ones that newer plans replace. */
export function PlansPage({ plans, mixed, onPlan, onRound, onAdd }: Props) {
  const scroll = useScroll("plans");
  const nameOfProject = useNameOf();
  const all = inRounds(plans.filter((plan) => !plan.archived));
  const going = all.filter((it) => (isRound(it) ? it.plans.some(isGoing) : isGoing(it)));
  const done = all.filter((it) => !going.includes(it));
  const of = (project: string) => mixed && <small>{nameOfProject(project)}</small>;
  const row = (it: Plan | Round) =>
    isRound(it) ? (
      <li key={`round ${it.key}`} className={going.includes(it) ? undefined : "over"}>
        <button type="button" title={it.name} onClick={() => onRound(it)}>
          <PlanDots />
          <b>{it.name}</b>
          <small title="Plans you're done with">
            {doneIn(it)} of {it.plans.length} plans
          </small>
          {of(it.plans[0]?.project ?? "")}
          {!going.includes(it) && <Over whole={it.plans.every((plan) => left(plan) === 0)} />}
        </button>
        <RoundLights round={it} />
      </li>
    ) : (
      <li key={keyOf(it)} className={going.includes(it) ? undefined : "over"}>
        <button type="button" title={[nameOf(it), it.title && it.branch].filter(Boolean).join("\n")} onClick={() => onPlan(it)}>
          <PlanDots />
          <b>{inList(it).replaceAll("`", "")}</b>
          {of(it.project)}
          <PlanEnds plan={it} />
        </button>
        {!isWaiting(it) && <Lights plan={it} on={it.begun && isGoing(it) ? it.on : ""} onStep={(step) => onPlan(it, step)} />}
      </li>
    );
  const folded = (name: string, rows: Plan[] | (Plan | Round)[]) => (
    <div className="archive">
      <Folded name={name}>{rows.map((it) => <ol key={isRound(it) ? it.key : keyOf(it)}>{row(it)}</ol>)}</Folded>
    </div>
  );
  return (
    <main className="list-page round-page plans-page" ref={scroll}>
      <header className="page-top">
        <h1>Test plans</h1>
        {onAdd && (
          <button type="button" className="quiet with-dots" onClick={onAdd}>
            <PlusIcon /> <span className="caps">Add a plan</span>
          </button>
        )}
      </header>
      {going.length > 0 ? <ol>{going.map(row)}</ol> : <p className="kept">There&apos;s nothing to test now. A plan that Claude sends comes here.</p>}
      {folded("Finished", done)}
      {folded("Archive", plans.filter((plan) => plan.archived))}
    </main>
  );
}

/** What its lights don't say. */
function PlanEnds({ plan }: { plan: Plan }) {
  if (isWaiting(plan)) return <Waits plan={plan} />;
  if (isTaken(plan)) return <Locked plan={plan} />;
  if (waitsForOthers(plan) && !plan.ended) return <Yours />;
  if (isApart(plan) && toChoose(plan).length > 0) return <small className="to-see">{toChoose(plan).length} you don&apos;t agree on</small>;
  return isGoing(plan) ? null : <Over whole={left(plan) === 0} />;
}

/** As many lights as there's always room for beside a round's name. */
const MOST = 20;

/** How far you are in a round. */
function RoundLights({ round }: { round: Round }) {
  const steps = stepsIn(round);
  const lights = lightsOf(round, MOST);
  return (
    <div className="progress">
      <div className={lights.length > 10 ? "lights for-many-plans" : "lights for-plans"} aria-hidden="true">
        {lights.map((it, at) => (
          <u key={at} className={`is-${it}`} />
        ))}
      </div>
      <span className="far">
        {steps.done} of {steps.all}
      </span>
    </div>
  );
}
