import type { ReactNode } from "react";
import { LeftIcon, RightIcon } from "./icons";

export interface Steps {
  /** "1 of 9". */
  words: string;
  onBefore: (() => void) | undefined;
  onAfter: (() => void) | undefined;
}

interface Props extends Steps {
  /** What's after this one, if it isn't another note. */
  after?: string;
  /** You're typing: an arrow would lose it. */
  still: boolean;
}

/** Which of the notes it is, and the arrows to the one before and the one after. */
export function Steer({ words, onBefore, onAfter, after = "Next note", still }: Props) {
  const arrow = (name: string, key: string, go: (() => void) | undefined, icon: ReactNode) => (
    <button type="button" title={name} aria-label={name} aria-keyshortcuts={key} disabled={!go || still} onClick={go}>
      {icon}
    </button>
  );
  return (
    <nav className="steer" aria-label="Notes">
      <small>{words}</small>
      {arrow("Previous note", "ArrowLeft", onBefore, <LeftIcon />)}
      {arrow(after, "ArrowRight", onAfter, <RightIcon />)}
    </nav>
  );
}
