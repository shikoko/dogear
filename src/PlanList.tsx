import { PlanDots } from "./dots";
import { Folded } from "./Folded";
import { toChoose } from "./lib/each";
import { inList, isApart, isGoing, isTaken, isWaiting, keyOf, left, nameOf, waitsForOthers } from "./lib/plans";
import { doneIn, inRounds, isRound, type Round } from "./lib/rounds";
import type { Plan } from "./planApi";
import { Locked, Over, Waits, Yours } from "./PlanSigns";
import { Item } from "./SidebarItem";

interface Props {
  /** In the order to list them. */
  plans: Plan[];
  /** The key of the plan that's showing, or of one in the round that is. */
  on: string | null;
  onPlan: (plan: Plan) => void;
  onRound: (round: Round) => void;
}

/** The test plans in the sidebar, with one row for all the plans of a round. Folded under them are the finished ones, and
    the archive with the ones that newer plans replace. */
export function PlanList({ plans, on, onPlan, onRound }: Props) {
  const archived = plans.filter((plan) => plan.archived);
  const all = inRounds(plans.filter((plan) => !plan.archived));
  const plansIn = (it: Plan | Round) => (isRound(it) ? it.plans : [it]);
  const isOn = (it: Plan | Round) => plansIn(it).some((plan) => keyOf(plan) === on);
  // The one you're looking at stays where it is.
  const going = all.filter((it) => isOn(it) || plansIn(it).some(isGoing));
  const done = all.filter((it) => !going.includes(it));
  const item = (it: Plan | Round) =>
    isRound(it) ? (
      <Item key={`round ${it.key}`} on={isOn(it)} onClick={() => onRound(it)}>
        <PlanDots /> <b title={it.name}>{it.name}</b> <RoundEnds round={it} />
      </Item>
    ) : (
      <Item key={keyOf(it)} on={isOn(it)} onClick={() => onPlan(it)}>
        <PlanDots /> <b title={[nameOf(it), it.title && it.branch].filter(Boolean).join("\n")}>{inList(it)}</b> <PlanEnds plan={it} />
      </Item>
    );
  return (
    <>
      {going.map(item)}
      <Folded name="Finished">{done.map(item)}</Folded>
      <Folded name="Archive">{archived.map(item)}</Folded>
    </>
  );
}

/** What's at the end of its row. */
function PlanEnds({ plan }: { plan: Plan }) {
  if (isWaiting(plan)) return <Waits plan={plan} />;
  if (isTaken(plan)) return <Locked plan={plan} />;
  if (waitsForOthers(plan) && !plan.ended) return <Yours />;
  if (isApart(plan) && toChoose(plan).length > 0) return <span title="Steps you don't agree on">{toChoose(plan).length}</span>;
  if (isGoing(plan)) return <span title="Steps left">{left(plan)}</span>;
  return <Over whole={left(plan) === 0} />;
}

function RoundEnds({ round }: { round: Round }) {
  if (!round.plans.some(isGoing)) return <Over whole={round.plans.every((plan) => left(plan) === 0)} />;
  return (
    <span title="Plans you're done with">
      {doneIn(round)}/{round.plans.length}
    </span>
  );
}
