import type { ReactNode } from "react";
import { RunningDots } from "./dots";

interface Props {
  name: string;
  words?: ReactNode;
  /** What it does, if there are no words for it. */
  label?: string | undefined;
  /** More about what it does, for the pointer. */
  title?: string | undefined;
  /** It was pressed, and what it does takes a moment. */
  busy?: boolean;
  onClick: (() => void) | undefined;
}

/** A key at the bottom of the small box and what it does, which a click does too. */
export function BoxKey({ name, words, label, title, busy, onClick }: Props) {
  return (
    <button
      type="button"
      className="switch"
      title={title}
      aria-label={label}
      aria-busy={busy}
      disabled={!onClick}
      // The caret stays where you're typing.
      onMouseDown={(event) => event.preventDefault()}
      onClick={onClick}
    >
      {name && <kbd>{busy ? <RunningDots small /> : name}</kbd>} {words}
    </button>
  );
}
