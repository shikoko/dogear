import type { KeyboardEvent, PointerEvent } from "react";

interface Props {
  label: string;
  title?: string;
  /** Where it is, and how far it goes. */
  at: number;
  most: number;
  /** The same in words. */
  words: string;
  onGo: (at: number) => void;
  /** One step on, or back. */
  onStep: (by: 1 | -1) => void;
}

/** A row of lights, lit up to where something is. A click or a drag goes to another place. */
export function LightsLine({ label, title, at, most, words, onGo, onStep }: Props) {
  const part = most ? `${Math.min(100, (at / most) * 100)}%` : "0%";

  function go(event: PointerEvent<HTMLDivElement>) {
    const { left, width } = event.currentTarget.getBoundingClientRect();
    onGo(Math.min(1, Math.max(0, (event.clientX - left) / width)) * most);
  }

  function onKey(event: KeyboardEvent) {
    if (event.key === "Home") onGo(0);
    if (event.key === "End") onGo(most);
    if (event.key === "ArrowUp") onStep(1);
    if (event.key === "ArrowDown") onStep(-1);
  }

  return (
    <div
      className="lights-line"
      role="slider"
      tabIndex={0}
      aria-label={label}
      title={title}
      aria-valuemin={0}
      aria-valuemax={Number(most.toFixed(2))}
      aria-valuenow={Number(at.toFixed(2))}
      aria-valuetext={words}
      onKeyDown={onKey}
      onPointerDown={(event) => {
        if (event.button !== 0) return;
        event.currentTarget.setPointerCapture(event.pointerId);
        go(event);
      }}
      onPointerMove={(event) => event.currentTarget.hasPointerCapture(event.pointerId) && go(event)}
    >
      <span className="gone" style={{ width: part }} />
      <span className="here" style={{ left: part }} />
    </div>
  );
}
