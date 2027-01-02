import type { Listed, Status } from "../api";
import { StatusDots } from "../dots";
import { Empty } from "../Empty";
import { PlusIcon } from "../icons";
import { GROUPS } from "../lib/notes";
import { NoteRow } from "../NoteRow";
import { useScroll } from "../useScroll";
import { Said, type Undo } from "./Said";
import { Top } from "./Top";
import "../styles/list-page.css";
import "./styles/notes.css";

interface Props {
  tab: Status;
  onTab: (tab: Status) => void;
  of: (status: Status) => Listed[];
  onOpen: (note: Listed) => void;
  onAdd: () => void;
  /** There's a project for it. */
  canAdd: boolean;
  undo: Undo | undefined;
}

/** What to say where there's no note. */
const NONE: Partial<Record<Status, string>> = {
  check: "Nothing to check",
  claude: "Claude has no note now",
  new: "No new note",
};

/** The notes, by where they stand. The fixed ones are only on the PC. */
export function NotesOnPhone({ tab, onTab, of, onOpen, onAdd, canAdd, undo }: Props) {
  const scroll = useScroll(`phone ${tab}`);
  const shown = of(tab);
  return (
    <>
      <main className="list-page notes-page" ref={scroll}>
        <Top title="Notes">
          {canAdd && (
            <button type="button" className="quiet with-dots" onClick={onAdd}>
              <PlusIcon /> <span className="caps">New note</span>
            </button>
          )}
        </Top>
        <div className="tabs" role="group" aria-label="Which notes">
          {GROUPS.filter(({ status }) => status !== "fixed").map(({ status, name }) => (
            <button type="button" key={status} aria-pressed={tab === status} onClick={() => onTab(status)}>
              <StatusDots status={status} small /> <b>{name}</b> <span>{of(status).length}</span>
            </button>
          ))}
        </div>
        <ul className="rows">
          {shown.map((listed) => (
            <NoteRow key={listed.id} listed={listed} mixed={false} onOpen={() => onOpen(listed)} />
          ))}
        </ul>
        {shown.length === 0 && <Empty mood="asleep" title={NONE[tab] ?? ""} listed />}
      </main>
      {undo && <Said {...undo} />}
    </>
  );
}
