import type { Listed } from "./api";
import { LightsLine } from "./LightsLine";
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

/** Where the film is, as a row of lights, with a yellow one over it at each note. */
export function FilmLine({ player, notes, chosen, onNote }: Props) {
  const { at, length, seek, step } = player;
  const part = (seconds: number) => (length ? `${Math.min(100, (seconds / length) * 100)}%` : "0%");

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
      <LightsLine label="Where the film is" at={at} most={length} words={clock(at)} onGo={seek} onStep={step} />
    </div>
  );
}
