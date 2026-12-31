import { useState } from "react";
import type { Listed } from "./api";
import { PlanDots, StepDots } from "./dots";
import { howItWent, plansOf } from "./lib/wikiPlans";
import type { Plan } from "./planApi";
import { type Page, testPage } from "./wikiApi";
import { Words } from "./Words";
import "./styles/pixel-button.css";
import "./styles/page-plans.css";

interface Props {
  page: Page;
  /** Everyone's, as the notes. */
  plans: Plan[];
  notes: Listed[];
  onPlan: (plan: Plan) => void;
}

/** The test plans about a page: the version that each was tested on, and what was wrong. */
export function PagePlans({ page, plans, notes, onPlan }: Props) {
  const its = plansOf(page, plans);
  if (its.length === 0) return null;
  return (
    <section className="page-plans">
      <h2>Test plans</h2>
      {its.map((plan) => {
        const { says, state, wrong } = howItWent(plan, page, notes);
        return (
          <button type="button" className={`card is-${state}`} key={plan.name} onClick={() => onPlan(plan)}>
            {state === "open" ? <PlanDots /> : <StepDots kind={state} />}
            <span className="words">
              <strong>{plan.title || plan.name}</strong>
              <small>{says}</small>
              {wrong.map((it) => (
                <span className="was-wrong" key={it.key}>
                  <Words text={it.step} />
                  {it.why && <q>{it.why}</q>}
                </span>
              ))}
            </span>
          </button>
        );
      })}
    </section>
  );
}

/** Makes a test plan of the page's steps, and opens it. */
export function TestThis({ page, change, onPlan }: Pick<Props, "page" | "onPlan"> & { change: (asked: Promise<void>) => Promise<boolean> }) {
  const [making, setMaking] = useState(false);
  async function make() {
    if (making) return;
    setMaking(true);
    const made: Plan[] = [];
    await change(testPage(page).then((plan) => void made.push(plan)));
    for (const plan of made) onPlan(plan);
    setMaking(false);
  }
  return (
    <button type="button" className="pixel test-this" title="Make a test plan of these steps, for the version you're running" disabled={making} onClick={() => void make()}>
      <PlanDots small /> <span className="caps">Test this</span>
    </button>
  );
}
