import { useState } from "react";
import { DownDots, PlanDots, UpDots } from "./dots";
import { inList, isGoing, isWaiting, keyOf, left, nameOf } from "./lib/plans";
import { doneIn, inRounds, isRound, type Round } from "./lib/rounds";
import type { Plan } from "./planApi";
import { Over, Waits } from "./PlanSigns";
import { Item } from "./SidebarItem";

interface Props {
  /** In the order to list them. */
  plans: Plan[];
  /** The key of the plan that's showing, or of one in the round that is. */
  on: string | null;
  onPlan: (plan: Plan) => void;
  onRound: (round: Round) => void;
}

/** The test plans in the sidebar, with one row for all the plans of a round, and the finished ones folded under them. */
export function PlanList({ plans, on, onPlan, onRound }: Props) {
  const [finished, setFinished] = useState(false);
  const all = inRounds(plans);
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
      {done.length > 0 && (
        <button type="button" aria-expanded={finished} onClick={() => setFinished(!finished)}>
          {finished ? <UpDots /> : <DownDots />} <b>Finished</b> <span>{done.length}</span>
        </button>
      )}
      {finished && done.map(item)}
    </>
  );
}

/** What's at the end of its row. */
function PlanEnds({ plan }: { plan: Plan }) {
  if (isWaiting(plan)) return <Waits plan={plan} />;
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
