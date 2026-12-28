import { useEffect, useRef } from "react";
import type { Listed } from "./api";
import { StepDots } from "./dots";
import { checkedAt, saidAt, saidIn } from "./lib/plans";
import { besideIt, forEachNote } from "./lib/shared";
import type { Plan, Step } from "./planApi";
import { Thumbnail } from "./Thumbnail";
import type { Keys } from "./useKeys";
import "./styles/its-notes.css";

interface Props {
  plan: Plan;
  /** The step, for the note you're at. */
  here: Step;
  notes: Listed[];
  /** Says what was done about each too, where nothing else does. */
  fixes?: boolean;
  onStep: (key: string) => void;
}

/** The notes of a step that checks several, with your answer to each. You're at one of them, and that's the one you can say
 *  is still wrong. */
export function ItsNotes({ plan, here, notes, fixes = false, onStep }: Props) {
  const all = useRef<HTMLDivElement>(null);
  useEffect(() => {
    // The arrows can go to one that's out of sight. Newer browsers return a promise from this.
    void all.current?.querySelector("[aria-current=true]")?.scrollIntoView({ block: "nearest" });
  }, [here.key]);
  return (
    <div className="its-notes" ref={all}>
      {forEachNote(plan, here).map((one) => {
        const its = checkedAt(plan, one, notes);
        const state = saidAt(plan, one);
        const kind = state === "open" && plan.before[one.key] ? "again" : state;
        const said = (state === "wrong" && plan.answers[one.key]?.text) || (fixes && its?.note.fix);
        return (
          <button
            type="button"
            className={`its-note is-${kind}`}
            key={one.key}
            aria-current={one.key === here.key}
            // What you're typing keeps the caret.
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => onStep(one.key)}
          >
            <span className="its-state" role="img" aria-label={{ done: "Fixed", wrong: "Still wrong", again: "Test again", open: "Open", skipped: "Skipped" }[kind]}>
              <StepDots kind={kind} />
            </span>
            <span className="words">
              <b>{its?.note.text ?? saidIn(one.note)}</b>
              {said && <small>{said}</small>}
            </span>
            {its && <Thumbnail listed={its} />}
          </button>
        );
      })}
    </div>
  );
}

/** ↑ and ↓ go from one of its notes to the next. */
export function noteKeys(plan: Plan, here: Step | undefined, go: (key: string) => void): Keys {
  if (!here || here.of < 2) return {};
  const to = (by: 1 | -1) => () => {
    const next = besideIt(plan, here, by);
    if (next) go(next.key);
  };
  return { arrowup: to(-1), arrowdown: to(1) };
}

/** Which keys those are. */
export const NoteArrows = () => (
  <span className="note-arrows" aria-hidden="true">
    <kbd>↑</kbd>
    <kbd>↓</kbd>
  </span>
);
