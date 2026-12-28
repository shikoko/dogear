import type { Listed } from "./api";
import { StatusDots } from "./dots";
import type { Film } from "./filmApi";
import { RightIcon } from "./icons";
import { clock } from "./lib/films";
import { keyOf } from "./lib/notes";
import { Thumbnail } from "./Thumbnail";

interface Props {
  film: Film;
  /** The ones on this film, in its order. */
  notes: Listed[];
  /** The version that's showing. */
  number: number;
  /** The key of the note whose moment is showing. */
  chosen: string;
  /** Goes to its moment. */
  onShow: (note: Listed) => void;
  /** Opens the note itself. */
  onOpen: (note: Listed) => void;
}

/** What you said about a film, the version that's showing first. */
export function FilmCards({ film, notes, number, chosen, onShow, onOpen }: Props) {
  const numbers = film.versions.map((_, at) => at + 1).sort((a, b) => Number(b === number) - Number(a === number) || b - a);
  const groups = numbers.map((it) => ({ number: it, notes: notes.filter((note) => note.note.film?.version === it) }));
  if (notes.length === 0) {
    return (
      <div className="film-notes">
        <section>
          <h2>Your notes</h2>
          <p>Pause where something&apos;s wrong, and press W or draw on the picture.</p>
        </section>
      </div>
    );
  }
  return (
    <div className="film-notes">
      {groups
        .filter((group) => group.notes.length > 0)
        .map((group) => (
          <section key={group.number}>
            <h2>{film.versions.length > 1 ? `Your notes on version ${group.number}` : "Your notes"}</h2>
            <div>
              {group.notes.map((it) => (
                <div className="on-film" key={keyOf(it)}>
                  <button type="button" className="card" aria-current={keyOf(it) === chosen} title={it.note.text} onClick={() => onShow(it)}>
                    <Thumbnail listed={it} />
                    <span className="words">
                      <strong>{it.note.text}</strong>
                      <small>
                        <StatusDots status={it.note.status} small /> {clock(it.note.film?.seconds ?? 0)}
                      </small>
                    </span>
                  </button>
                  {keyOf(it) === chosen && (
                    <button type="button" className="quiet" title="Open the note" aria-label="Open the note" onClick={() => onOpen(it)}>
                      <RightIcon />
                    </button>
                  )}
                </div>
              ))}
            </div>
          </section>
        ))}
    </div>
  );
}
