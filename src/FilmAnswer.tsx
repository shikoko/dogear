import { PencilDots } from "./dots";
import type { Film, FilmAnswer as Answer } from "./filmApi";
import { Verdict } from "./Verdict";

interface Props {
  answer: Answer | null;
  /** You made a note on it, so Enter says that it needs changes. */
  noted: boolean;
  next: Film | undefined;
  onAnswer: (answer: Answer | null) => void;
  onNote: () => void;
  onNext: () => void;
}

/** What you do with a film: a note on this moment of it, as many as you like, and then the answer that you're through with it. */
export function FilmAnswer({ answer, noted, next, onAnswer, onNote, onNext }: Props) {
  const say = (it: Answer) => it !== answer && onAnswer(it);
  return (
    <div className="actions">
      <Verdict
        keys={answer ? ["", ""] : noted ? ["", "Enter"] : ["Enter", ""]}
        words={["Looks right", "Needs changes"]}
        answer={answer ? (answer === "right" ? "fixed" : "wrong") : undefined}
        onFixed={() => say("right")}
        onWrong={() => say("wrong")}
      />
      {answer && (
        <div className="done">
          <span role="status">{answer === "right" ? "You said it looks right." : "You said it needs changes."}</span>
          <button type="button" title="Ctrl+Z" onClick={() => onAnswer(null)}>
            Undo
          </button>
        </div>
      )}
      <span className="tail">
        <button type="button" className="pixel add" title="Add a note (W)" aria-label="Add a note" aria-keyshortcuts="W" onClick={onNote}>
          <PencilDots /> <span className="caps">Add a note</span> <kbd aria-hidden="true">W</kbd>
        </button>
        {answer && next && (
          <button type="button" className="pixel accent" aria-label="Next film" title={next.title} onClick={onNext}>
            <span className="caps">
              Next<span className="film-word"> film</span>
            </span>{" "}
            <kbd aria-hidden="true">Enter</kbd>
          </button>
        )}
      </span>
    </div>
  );
}
