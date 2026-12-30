import type { Listed, Running } from "./api";
import { BeforeAfter } from "./BeforeAfter";
import { StatusDots, StepDots } from "./dots";
import { UpdateFirst, WhereFixed } from "./FixVersion";
import { ItsNotes, NoteArrows } from "./ItsNotes";
import { answerable, checkedAt, saidIn, stateOf, whyWrong } from "./lib/plans";
import { forEachNote } from "./lib/shared";
import { runningFor } from "./lib/version";
import { NoteCards } from "./NoteCards";
import type { Plan, Step } from "./planApi";
import { Tries } from "./Tries";

interface Props {
  plan: Plan;
  /** The step, for the note you're at if it checks several. */
  here: Step;
  notes: Listed[];
  running: Running[];
  keys: boolean;
  onNote: (note: Listed) => void;
  onStep: (key: string) => void;
}

/** The note a step checks, with Before and After if there's a fix. If it checks several, they're all there, and the one
 *  you're at is under them. */
export function NoteAtStep({ plan, here, notes, running, keys, onNote, onStep }: Props) {
  const several = here.of > 1;
  const checks = checkedAt(plan, here, notes);
  const fixed = checks && answerable(checks);
  const older = runningFor(plan.project, plan.version, running).older;
  const state = stateOf(plan, here);
  const why = checks && !fixed ? whyWrong(plan, here, notes) : [];
  return (
    <li className={checks ? "note-at-step" : `note-at-step is-${state}`}>
      {checks ? <StatusDots status={checks.note.status} /> : <StepDots kind={state} />}
      <h2>
        <span className="caps">{several ? titleFor(plan, here, notes) : fixed && checks.note.status === "check" ? "Is your note fixed?" : why.length > 1 ? "Your notes" : "Your note"}</span>
        {several && <NoteArrows />}
      </h2>
      {several && <ItsNotes plan={plan} here={here} notes={notes} onStep={onStep} />}
      {fixed && (
        <>
          {!several && <p className="said">{checks.note.text}</p>}
          {!older && <UpdateFirst listed={checks} apps={running} />}
          <BeforeAfter key={checks.id} listed={checks} keys={keys} />
          <p className="fix">{checks.note.fix}</p>
          <WhereFixed listed={checks} apps={running} />
          <Tries listed={checks} />
        </>
      )}
      {why.length > 0 && <NoteCards notes={why} onNote={onNote} />}
      {!checks && (
        <>
          {!several && <p className="said">{saidIn(here.note)}</p>}
          {/* Dogear does that some time after it's fixed. */}
          <p className="fix">This note is deleted.</p>
        </>
      )}
    </li>
  );
}

function titleFor(plan: Plan, here: Step, notes: Listed[]): string {
  const waits = forEachNote(plan, here).some((it) => checkedAt(plan, it, notes)?.note.status === "check");
  return waits ? `Are your ${here.of} notes fixed?` : `Your ${here.of} notes`;
}
