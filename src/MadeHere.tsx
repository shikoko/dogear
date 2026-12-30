import type { Listed } from "./api";
import { StatusDots } from "./dots";

/** There's room for this many beside everything else. */
const MOST = 3;

/** The notes you made at a step, in the small box. They say why it's wrong, so Wrong doesn't ask. */
export function MadeHere({ notes }: { notes: Listed[] }) {
  const more = notes.length - MOST;
  return (
    <>
      {notes.slice(0, MOST).map(({ id, note }) => (
        <div className="part noted" key={id}>
          <StatusDots status={note.status} small />
          <p>{note.text}</p>
        </div>
      ))}
      {more > 0 && (
        <small className="more">
          and {more} more {more === 1 ? "note" : "notes"}
        </small>
      )}
    </>
  );
}
