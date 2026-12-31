import { useState } from "react";
import type { Listed } from "./api";
import { DownDots, PencilDots, StatusDots, UpDots } from "./dots";
import { notesOf } from "./lib/wiki";
import { NoteCards } from "./NoteCards";
import { useKeys } from "./useKeys";
import { noteOnPage, type Page } from "./wikiApi";
import { WordsBox } from "./WordsBox";
import "./styles/page-notes.css";

interface Props {
  page: Page;
  /** Everyone's. */
  notes: Listed[];
  change: (asked: Promise<void>) => Promise<boolean>;
  onNote: (note: Listed) => void;
}

/** The notes that belong to a page: what's still to do, what's ready to check, and the fixed ones once you ask for them. */
export function PageNotes({ page, notes, change, onNote }: Props) {
  const [writing, setWriting] = useState(false);
  const [open, setOpen] = useState(false);
  const { todo, check, fixed } = notesOf(page, notes);
  useKeys(writing || page.archived ? null : { w: () => setWriting(true) });
  if (page.archived && todo.length + check.length + fixed.length === 0) return null;
  return (
    <section className="page-notes">
      <h2>Notes</h2>
      {check.length > 0 && (
        <div>
          <h3 className="status-check">
            <StatusDots status="check" small /> Ready to check
          </h3>
          <NoteCards notes={check} onNote={onNote} />
        </div>
      )}
      {todo.length > 0 && (
        <div>
          <h3>
            <StatusDots status="new" small /> To do
          </h3>
          <NoteCards notes={todo} about={(it) => (it.note.status === "claude" ? "With Claude" : "")} onNote={onNote} />
        </div>
      )}
      {fixed.length > 0 && (
        <div>
          <button type="button" className="quiet its-fixed" aria-expanded={open} onClick={() => setOpen(!open)}>
            {open ? <UpDots /> : <DownDots />} {fixed.length} fixed
          </button>
          {open && <NoteCards notes={fixed} onNote={onNote} />}
        </div>
      )}
      {writing && (
        <WordsBox
          asks="What's wrong?"
          onSend={async (text) => {
            if (await change(noteOnPage(page, text))) setWriting(false);
          }}
          onCancel={() => setWriting(false)}
        >
          <span className="caps">Save</span>
        </WordsBox>
      )}
      {!writing && !page.archived && (
        <button type="button" className="quiet add-more" aria-keyshortcuts="W" title="W" onClick={() => setWriting(true)}>
          <PencilDots /> <span className="caps">Add a note about this page</span>
        </button>
      )}
    </section>
  );
}
