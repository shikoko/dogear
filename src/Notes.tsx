import type { Listed, Settings } from "./api";
import * as api from "./api";
import { Arrange } from "./Arrange";
import { CopyNew } from "./CopyNew";
import type { Group } from "./lib/arrange";
import { FirstNote, NoneFit, NoNotes, NothingToCheck } from "./NoNotes";
import { NotesPage } from "./NotesPage";
import type { NoteList, NoteLook } from "./useNoteLook";

interface Props {
  /** The project's, or everyone's. */
  notes: Listed[];
  list: NoteList;
  look: NoteLook;
  /** They're from more than one project. */
  mixed: boolean;
  /** Notes were fixed before, and are deleted now. */
  before: boolean;
  settings: Settings;
  change: (asked: Promise<void>) => Promise<boolean>;
  onCopy: (notes: Listed[]) => void;
  onOpen: (note: Listed) => void;
}

/** The notes, with what there is to do with the ones that are listed. */
export function Notes({ notes, list, look, mixed, before, settings, change, onCopy, onOpen }: Props) {
  if (notes.length === 0) return <FirstNote settings={settings} before={before} />;
  const { tab, copied, arranged } = look;
  const here = list.of(tab);
  const groups = list.groups(tab);
  const first = list.first();
  const copyNew = (from: Listed[]) => <CopyNew notes={from.filter((it) => !it.unreadable)} copied={copied} onCopy={onCopy} />;
  const fresh = list.of("new").filter((it) => !it.unreadable);

  /** A part belongs to its project, so it changes there. */
  async function rename({ part = "", notes }: Group, name: string) {
    for (const folder of new Set(notes.map((it) => it.project))) {
      if (!(await change(api.renamePart(folder, part, name)))) return false;
    }
    return true;
  }

  const nothing = () => {
    if (here.length > 0) return <NoneFit onAll={look.onEverything} />;
    if (tab === "check") return <NothingToCheck count={list.of("claude").length} onClaude={() => look.onTab("claude")} />;
    return <NoNotes status={tab} settings={settings} copied={copied} mixed={mixed} before={before} copyNew={fresh.length > 0 && copyNew(fresh)} />;
  };
  return (
    <NotesPage
      tab={tab}
      onTab={look.onTab}
      counts={list.counts}
      groups={groups}
      mixed={mixed}
      onOpen={onOpen}
      onRename={rename}
      action={
        tab === "new" && groups.length > 0 ? (
          copyNew(groups.flatMap((it) => it.notes))
        ) : tab === "check" && first ? (
          <button type="button" className="pixel accent" onClick={() => onOpen(first)}>
            <span className="caps">{list.counts.check === 1 ? "Check it" : `Check ${list.counts.check} notes`}</span>
          </button>
        ) : null
      }
      tools={here.length > 0 && <Arrange notes={here} fields={list.fields} by={list.by(tab)} arranged={arranged} wanted={list.wanted} />}
      empty={groups.length === 0 && nothing()}
    />
  );
}

