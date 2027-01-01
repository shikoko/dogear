import type { Listed } from "./api";
import { By } from "./By";
import type { Case, Tested } from "./caseApi";
import { CaseDots } from "./CaseState";
import { lastWorked } from "./lib/cases";
import { when } from "./lib/notes";
import type { Plan } from "./planApi";
import { Words } from "./Words";
import "./styles/page-plans.css";
import "./styles/case-page.css";

interface Props {
  it: Case;
  /** Everyone's. */
  plans: Plan[];
  notes: Listed[];
  onPlan: (plan: Plan, step?: string) => void;
  onNote: (note: Listed) => void;
}

/** Every time that a test case was tested, and the version it last worked in. */
export function CaseHistory({ it, plans, notes, onPlan, onNote }: Props) {
  return (
    <section className="case-history">
      <h2>{lastWorked(it)}</h2>
      {it.results.map((tested) => (
        <Time key={`${tested.plan} ${tested.at}`} it={it} tested={tested} plan={plans.find((plan) => plan.project === it.project && plan.name === tested.plan)} notes={notes} onPlan={onPlan} onNote={onNote} />
      ))}
    </section>
  );
}

function Time({ it, tested, plan, notes, onPlan, onNote }: Omit<Props, "plans"> & { tested: Tested; plan: Plan | undefined }) {
  const made = (tested.notes ?? []).map((id) => ({ id, note: notes.find((note) => note.project === it.project && note.id === id) }));
  const says = (
    <>
      <CaseDots state={tested.passed ? "passed" : "failed"} small />
      <b>{tested.version || "Version not known"}</b>
      <span>{tested.passed ? "Passed" : "Failed"}</span>
      <time>{when(tested.at)}</time>
    </>
  );
  return (
    <div className="a-time">
      {plan ? (
        <button type="button" className="its-time" title="Open the test plan" onClick={() => onPlan(plan)}>
          {says}
        </button>
      ) : (
        <p className="its-time">{says}</p>
      )}
      {tested.by !== undefined && <By project={it.project} by={tested.by} />}
      {(tested.wrong ?? []).map(({ step, text }, at) => (
        <p className="was-wrong" key={at}>
          <Words text={step} />
          {text && <q>{text}</q>}
        </p>
      ))}
      {made.map(({ id, note }) =>
        note ? (
          <button type="button" className="chip" key={id} title="Open the note" onClick={() => onNote(note)}>
            <span>{note.note.text}</span>
          </button>
        ) : null,
      )}
    </div>
  );
}
