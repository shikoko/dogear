import { type RefObject, useState } from "react";
import { type Case, startCases } from "./caseApi";
import { CaseDots } from "./CaseState";
import { PlanDots } from "./dots";
import { lastWorked } from "./lib/cases";
import type { Plan } from "./planApi";
import "./styles/page-plans.css";
import "./styles/page-cases.css";

interface Props {
  /** The page's, with what needs you first. */
  cases: Case[];
  change: (asked: Promise<void>) => Promise<boolean>;
  onPlan: (plan: Plan) => void;
  onCase: (it: Case) => void;
  at: RefObject<HTMLElement | null>;
}

/** The test cases of a page: where each stands, the version it last worked in, and a button that tests them all. */
export function PageCases({ cases, change, onPlan, onCase, at }: Props) {
  const [making, setMaking] = useState(false);
  const ready = cases.filter((it) => !it.unreadable);
  async function make(first: Case) {
    setMaking(true);
    const made: Plan[] = [];
    await change(startCases(first.project, ready.map((it) => it.name)).then((plan) => void made.push(plan)));
    for (const plan of made) onPlan(plan);
    setMaking(false);
  }
  const [first] = ready;
  return (
    <section className="page-plans page-cases" ref={at}>
      <h2>Test cases</h2>
      {first && (
        <button type="button" className="pixel test-this" title="Make a test plan of them, for the version you're running" disabled={making} onClick={() => void make(first)}>
          <PlanDots small /> <span className="caps">{ready.length === 1 ? "Test it" : `Test these ${ready.length}`}</span>
        </button>
      )}
      {cases.length === 0 && <p className="kept">None yet. Claude writes them when you ask.</p>}
      {cases.map((it) => (
        <button type="button" className="card" key={it.name} title="Open the test case" onClick={() => onCase(it)}>
          <CaseDots state={it.state} small />
          <span className="words">
            <strong>{it.title}</strong>
            {it.why && <small className="its-why">{it.why}</small>}
          </span>
          <small className="its-version">{lastWorked(it)}</small>
        </button>
      ))}
    </section>
  );
}
