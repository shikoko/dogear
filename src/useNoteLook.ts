import { useState } from "react";
import type { Listed, Status } from "./api";
import type { Copied } from "./CopyNew";
import { fitting, type Group, grouped, groupsBy, sorted, stillThere } from "./lib/arrange";
import { byBranch } from "./lib/checking";
import { fieldsOf } from "./lib/facts";
import { GROUPS } from "./lib/notes";
import { useArranged } from "./useArranged";

/** What's kept of the notes while you read one of them, or are somewhere else. */
export function useNoteLook() {
  const arranged = useArranged();
  /** Which ones are listed. */
  const [tab, setTab] = useState<Status>("check");
  /** The notes you answered in this round of checking, by their keys, the last one last. */
  const [done, setDone] = useState<string[]>([]);
  const [copied, setCopied] = useState<Copied | null>(null);
  return {
    arranged,
    tab,
    done,
    setDone,
    copied,
    setCopied,
    onTab: (tab: Status) => {
      setTab(tab);
      setCopied(null);
    },
    /** All of them again, as another project has its own parts. */
    onEverything: () => arranged.onWanted({}),
  };
}

export type NoteLook = ReturnType<typeof useNoteLook>;

/** The notes as they're listed. `notes` are the project's, or everyone's. */
export function noteList(notes: Listed[], { arranged }: NoteLook) {
  const fields = fieldsOf(notes);
  const wanted = stillThere(arranged.wanted, fields, notes);
  const fit = fitting(notes, wanted, fields);
  const of = (status: Status, from = notes) => from.filter((it) => it.note.status === status);
  const by = (status: Status) => groupsBy(arranged.by, fields, of(status));
  return {
    fields,
    wanted,
    of,
    by,
    /** With what you look for, in their order. */
    fit: sorted(fit, arranged.sort),
    counts: Object.fromEntries(GROUPS.map(({ status }) => [status, of(status, fit).length])) as Record<Status, number>,
    groups: (status: Status): Group[] => grouped(of(status, fit), by(status), arranged.sort),
    /** The ones on a branch are checked one after another, and this is the first. */
    first: (): Listed | undefined => byBranch(of("check", sorted(fit, arranged.sort)))[0]?.notes[0],
  };
}

export type NoteList = ReturnType<typeof noteList>;
