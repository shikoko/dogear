import { type ReactNode, useState } from "react";
import type { Listed, Status } from "./api";
import { KindDots, PencilDots, StatusDots } from "./dots";
import type { Group } from "./lib/arrange";
import { GROUPS, KEPT_DAYS, keyOf } from "./lib/notes";
import { Naming } from "./Naming";
import { NoteRow } from "./NoteRow";
import { useScroll } from "./useScroll";
import "./styles/list-page.css";
import "./styles/page-top.css";
import "./styles/pixel-button.css";

interface Props {
  /** Which ones are showing. */
  tab: Status;
  onTab: (tab: Status) => void;
  /** How many there are of each. */
  counts: Record<Status, number>;
  groups: Group[];
  /** They're from more than one project, so each says which. */
  mixed: boolean;
  onOpen: (note: Listed) => void;
  /** Gives a part of the app another name in all of its notes. True if it worked. */
  onRename: (group: Group, name: string) => Promise<boolean>;
  /** The one thing to do with all of them. */
  action: ReactNode;
  /** What chooses which ones, and their order. */
  tools: ReactNode;
  /** In the place of the list, when there's nothing in it. */
  empty: ReactNode;
}

/** The notes that stand at the same place, in a list over the whole width. */
export function NotesPage({ tab, onTab, counts, groups, mixed, onOpen, onRename, action, tools, empty }: Props) {
  const scroll = useScroll(`notes ${tab}`);
  return (
    <main className="list-page notes-page" ref={scroll}>
      <header className="page-top">
        <h1>Notes</h1>
        {action}
      </header>
      <div className="list-tools">
        <div className="tabs" role="group" aria-label="Which notes">
          {GROUPS.map(({ status, name }) => (
            <button type="button" key={status} aria-pressed={tab === status} onClick={() => onTab(status)}>
              <StatusDots status={status} small /> <b>{name}</b> <span>{counts[status]}</span>
            </button>
          ))}
        </div>
        {tools}
      </div>
      {tab === "fixed" && groups.length > 0 && (
        <p className="kept">A note goes to the Recycle Bin {KEPT_DAYS} days after you mark it fixed. It still counts in Statistics.</p>
      )}
      {groups.map((group) => (
        <section key={group.key} aria-label={group.name}>
          {!group.status && <Heading group={group} onRename={onRename} />}
          <ul className="rows">
            {group.notes.map((listed) => (
              <NoteRow key={keyOf(listed)} listed={listed} mixed={mixed} onOpen={() => onOpen(listed)} />
            ))}
          </ul>
        </section>
      ))}
      {empty}
    </main>
  );
}

/** Over notes that have the same kind, or the same of something else. */
function Heading({ group, onRename }: { group: Group; onRename: Props["onRename"] }) {
  const [naming, setNaming] = useState(false);
  if (naming && group.part) {
    return (
      <Naming
        what="The part's name"
        name={group.part}
        longest={30}
        hint="With another part's name, they become one."
        onName={(name) => onRename(group, name)}
        onEnd={() => setNaming(false)}
      />
    );
  }
  return (
    <h2 className="group">
      {group.kind && <KindDots kind={group.kind} />}
      <span className="caps">{group.name}</span>
      {group.part && (
        <button type="button" className="pen" title="Rename this part" aria-label={`Rename ${group.part}`} onClick={() => setNaming(true)}>
          <PencilDots />
        </button>
      )}
      <em>{group.notes.length}</em>
    </h2>
  );
}
