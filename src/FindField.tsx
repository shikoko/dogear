import { type KeyboardEvent, useRef } from "react";
import { FindDots } from "./dots";
import { useKeys } from "./useKeys";
import "./styles/find-field.css";

interface Props {
  /** "Find a page". */
  asks: string;
  said: string;
  onSay: (said: string) => void;
  /** What Enter opens. */
  onEnter?: () => void;
}

/** Where you type to find something in a list. Ctrl+F and / go to it, and Esc empties it. */
export function FindField({ asks, said, onSay, onEnter }: Props) {
  const box = useRef<HTMLInputElement>(null);
  function look() {
    box.current?.focus();
    box.current?.select();
  }
  useKeys({ "ctrl+f": look, "/": look });
  function onKey(event: KeyboardEvent) {
    if (event.key === "Enter" && !event.nativeEvent.isComposing) onEnter?.();
    if (event.key === "Escape") onSay("");
  }
  return (
    <label className="find-field">
      <FindDots />
      <input ref={box} type="text" value={said} placeholder={asks} aria-label={asks} spellCheck={false} onChange={(event) => onSay(event.target.value)} onKeyDown={onKey} />
    </label>
  );
}
