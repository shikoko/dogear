import type * as api from "./api";
import { Details } from "./Details";
import { DownDots, UpDots } from "./dots";
import { WhereFixed } from "./FixVersion";
import { Labels } from "./Labels";
import { Moments } from "./Moments";
import type { Shot } from "./useShot";
import { Tags } from "./Tags";
import { useKept } from "./useKept";

interface Props {
  listed: api.Listed;
  /** The parts of the app that its project's notes are about. */
  parts: string[];
  /** The versions of the apps that are running. */
  running: api.Running[];
  /** Without it, they're only there to read, as on an iPhone. */
  change?: (asked: Promise<void>) => Promise<boolean>;
  /** Goes to the film the note is about, if there is one. */
  onFilm?: (() => void) | undefined;
  /** The one the fix is on, if it isn't said already. */
  branch?: string | undefined;
  /** What the big picture shows, to choose a moment of the video for it. */
  shot?: Shot;
}

/** What you seldom need to know about a note: its labels, where the fix is, and where and when it was made. Once you open
 *  it, it's open for the next note too. */
export function NoteDetails({ listed, parts, running, change, onFilm, branch, shot }: Props) {
  const { note, unreadable } = listed;
  const [open, setOpen] = useKept("details");
  return (
    <section className="note-details">
      <button type="button" className="quiet" aria-expanded={open} onClick={() => setOpen(!open)}>
        {open ? <UpDots /> : <DownDots />} <span>Details</span>
      </button>
      {open && (
        <>
          {shot && <Moments listed={listed} shot={shot} />}
          <Tags image={!!note.picture} video={!!note.clip} seconds={note.clipSeconds} />
          {!unreadable && <Labels listed={listed} parts={parts} change={change} />}
          <WhereFixed listed={listed} apps={running} branch={branch} />
          <Details listed={listed} onFilm={onFilm} />
        </>
      )}
    </section>
  );
}
