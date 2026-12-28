import type { KeyboardEvent, PointerEvent } from "react";
import type { Listed } from "./api";
import { clock } from "./lib/films";
import { keyOf } from "./lib/notes";
import type { Player } from "./useFilm";

interface Props {
  player: Player;
  /** The notes on what's showing. */
  notes: Listed[];
  /** The key of the note that's chosen. */
  chosen: string;
  onNote: (note: Listed) => void;
}

/** Where the film is, as a row of lights, with a yellow one over it at each note. A click or a drag goes to another place. */
export function FilmLine({ player, notes, chosen, onNote }: Props) {
  const { at, length, seek, step } = player;
  const part = (seconds: number) => (length ? `${Math.min(100, (seconds / length) * 100)}%` : "0%");

  function go(event: PointerEvent<HTMLDivElement>) {
    const { left, width } = event.currentTarget.getBoundingClientRect();
    seek(Math.min(1, Math.max(0, (event.clientX - left) / width)) * length);
  }

  function onKey(event: KeyboardEvent) {
    if (event.key === "Home") seek(0);
    if (event.key === "End") seek(length);
    if (event.key === "ArrowUp") step(1);
    if (event.key === "ArrowDown") step(-1);
  }

  return (
    <div className="film-line">
      <div className="pins">
        {notes.map((it) => (
          <button
            type="button"
            key={keyOf(it)}
            aria-current={keyOf(it) === chosen}
            aria-label={`Your note at ${clock(it.note.film?.seconds ?? 0)}`}
            title={it.note.text}
            style={{ left: part(it.note.film?.seconds ?? 0) }}
            onClick={() => onNote(it)}
          />
        ))}
      </div>
      <div
        className="lights-line"
        role="slider"
        tabIndex={0}
        aria-label="Where the film is"
        aria-valuemin={0}
        aria-valuemax={Number(length.toFixed(2))}
        aria-valuenow={Number(at.toFixed(2))}
        aria-valuetext={clock(at)}
        onKeyDown={onKey}
        onPointerDown={(event) => {
          if (event.button !== 0) return;
          event.currentTarget.setPointerCapture(event.pointerId);
          go(event);
        }}
        onPointerMove={(event) => event.currentTarget.hasPointerCapture(event.pointerId) && go(event)}
      >
        <span className="gone" style={{ width: part(at) }} />
        <span className="here" style={{ left: part(at) }} />
      </div>
    </div>
  );
}
