import { StepDots, TickDots } from "./dots";
import { toChoose } from "./lib/each";
import { personOf } from "./lib/people";
import { SAID, stepsOf, titleOf } from "./lib/plans";
import { forEachNote } from "./lib/shared";
import { Name } from "./Name";
import type { Person } from "./peopleApi";
import { type Answer, chooseAnswer, type Plan, type Step } from "./planApi";
import { useKeys } from "./useKeys";
import { useShared } from "./useWho";
import { Words } from "./Words";
import "./styles/pixel-button.css";
import "./styles/panels.css";
import "./styles/home.css";
import "./styles/each.css";

interface Props {
  plan: Plan;
  change: (asked: Promise<void>) => Promise<boolean>;
  /** You've chosen everywhere, and go on to the results. */
  onDone: () => void;
}

interface Side {
  person: Pick<Person, "number" | "name">;
  you: boolean;
  answer: Answer;
}

/** The steps of a plan for everyone that you don't all agree on, each with what everyone says. One of you chooses. */
export function Settle({ plan, change, onDone }: Props) {
  const shared = useShared(plan.project);
  const apart = plan.each?.apart ?? [];
  const left = toChoose(plan).length;
  const steps = plan.sections.flatMap((section) => section.steps).filter((it) => apart.includes(it.key));
  // One step can check several notes, and then you can agree about some of them.
  const same = stepsOf(plan).filter((step) => !forEachNote(plan, step).some((it) => apart.includes(it.key))).length;
  useKeys(left === 0 ? { enter: onDone } : null);
  if (!shared || !plan.each) return null;
  const me = personOf(shared, shared.me);
  const others = plan.each.others;
  const sidesOf = ({ key }: Step): Side[] =>
    [{ person: me, you: true, answer: plan.answers[key] }, ...others.map((it) => ({ person: it, you: false, answer: it.answers[key] }))].flatMap(
      ({ answer, ...side }) => (answer && answer.verdict !== "skipped" ? [{ ...side, answer }] : []),
    );
  return (
    <main className="home plan-end settle">
      <section className="panel top">
        <div>
          <h1>You don&apos;t all agree on {apart.length === 1 ? "1 step" : `${apart.length} steps`}</h1>
          <p>
            {same > 0 && `You agree on the other ${same}. `}You choose which answer counts, and Claude reads them all.
          </p>
        </div>
        {left > 0 ? (
          <span className="far">
            {apart.length - left} of {apart.length}
          </span>
        ) : (
          <button type="button" className="pixel accent" aria-keyshortcuts="Enter" onClick={onDone}>
            <span className="caps">Go on</span> <kbd aria-hidden="true">Enter</kbd>
          </button>
        )}
      </section>
      {steps.map((step) => (
        <section className="panel" key={step.key} aria-label={titleOf(step).replaceAll("`", "")}>
          <h3>
            <Words text={titleOf(step)} />
          </h3>
          <div className="sides">
            {sidesOf(step).map((side) => (
              <Say
                key={side.person.number}
                {...side}
                counts={plan.each?.chosen[step.key]?.person === side.person.number}
                onChoose={() => void change(chooseAnswer(plan, step.key, side.person.number))}
              />
            ))}
          </div>
        </section>
      ))}
    </main>
  );
}

function Say({ person, you, answer: { verdict, text }, counts, onChoose }: Side & { counts: boolean; onChoose: () => void }) {
  return (
    <div className={counts ? "counts" : undefined}>
      <div className={`says is-${verdict}`}>
        <StepDots kind={verdict} /> <b>{SAID[verdict]}</b> <Name person={person} you={you} />
      </div>
      <p>{text}</p>
      <button type="button" className={counts ? "pixel accent" : "pixel"} aria-pressed={counts} onClick={onChoose}>
        {counts && <TickDots />} <span className="caps">{counts ? "This one counts" : "Choose this one"}</span>
      </button>
    </div>
  );
}
