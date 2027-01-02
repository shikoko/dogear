import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AddFirst } from "./AddFirst";
import * as api from "./api";
import { draftAt, isTaken, isWaiting, keyOf as planKey, left, stepsOf } from "./lib/plans";
import { newest } from "./lib/newest";
import { wholeKey } from "./lib/shared";
import { resizeHidden } from "./lib/resize";
import { NotReadyBox } from "./NotReady";
import { backToStep } from "./planApi";
import { StepBox } from "./StepBox";
import { OfflineBox, TakenBox } from "./Taken";
import { useBoxPages } from "./useBoxPages";
import { useFit } from "./useFit";
import { choosePage } from "./wikiApi";
import { WriteNote } from "./WriteNote";
import { WikiBox } from "./WikiBox";
import "./styles/note.css";

/** Escape pressed again this soon after the box is small was meant for the large one. In milliseconds. */
const TWICE = 500;

/** The small box you type a note in. It's one window, hidden between notes, and the box is at its bottom (useFit.ts). */
export function NoteBox() {
  const [note, setNote] = useState<api.NoteView | null>(null);
  /** The number of the note whose picture is large, to draw on. */
  const [large, setLarge] = useState<number | null>(null);
  /** Hidden while the window changes size, or the old layout would show in the new window for a moment. */
  const [resizing, setResizing] = useState(false);
  const smallSince = useRef(-TWICE);
  /** Answers to a plan's questions that were typed and not saved, by the steps' keys. The box may close meanwhile. */
  const [drafts, setDrafts] = useState<Record<string, string>>({});
  /** The number of the box that a plan had something left in, so that reaching its end there is news. */
  const [unfinished, setUnfinished] = useState<number | null>(null);
  const drawing = note !== null && note.number === large;
  const box = useRef<HTMLElement>(null);
  const { pages, notes } = useBoxPages(!!note?.wiki || !!note?.choosing, note?.number);
  const has = useMemo(() => note && { number: note.number, pages }, [note, pages]);
  useFit(box, drawing || resizing ? null : has);

  const [asks] = useState(newest);
  const load = useCallback(async () => {
    const isNews = asks();
    const now = await api.noteBox();
    if (!isNews()) return;
    setNote(now);
    if (now?.plan && left(now.plan) > 0) setUnfinished(now.number);
  }, [asks]);

  useEffect(() => {
    void load();
    const listening = api.onNoteBox(() => void load());
    return () => void listening.then((stop) => stop());
  }, [load]);

  /** Makes the box large for this note, or small again. */
  const resize = useCallback(async (number: number | null) => {
    setResizing(true);
    try {
      await resizeHidden(
        () => api.drawOnNote(number !== null),
        () => setLarge(number),
      );
    } finally {
      if (number === null) smallSince.current = performance.now();
      setResizing(false);
    }
  }, []);

  const close = useCallback(() => {
    setNote(null);
    void api.discardNote();
  }, []);

  const turn = useCallback((page: string) => setNote((now) => (now?.wiki ? { ...now, wiki: { ...now.wiki, page } } : now)), []);

  useEffect(() => {
    const onKey = (event: globalThis.KeyboardEvent) => {
      if (event.key !== "Escape" || event.isComposing) return;
      // Held down, or pressed twice by accident, it mustn't throw the note away.
      if (event.repeat || resizing || performance.now() - smallSince.current < TWICE) return;
      if (drawing) {
        void resize(null);
        return;
      }
      if (note?.choosing) {
        void choosePage(false);
        return;
      }
      if (note?.back && !note.plan && !note.wiki) {
        void backToStep();
        return;
      }
      close();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [drawing, resizing, resize, note, close]);

  if (!note) return null;
  /** Who else is on the plan, or nobody can say. Then its step doesn't show. */
  const held = note.plan && isTaken(note.plan) ? note.plan.held : null;
  const offline = !!note.plan && note.offline && !note.plan.held;
  return (
    <main ref={box} className={`note${drawing ? " large" : ""}${resizing ? " resizing" : ""}`} key={note.number}>
      <div className="fold" aria-hidden="true" />
      {held && note.plan && <TakenBox plan={note.plan} held={held} free={note.free} onClose={close} />}
      {offline && <OfflineBox onClose={close} />}
      {note.plan && isWaiting(note.plan) && <NotReadyBox plan={note.plan} onClose={close} />}
      {note.plan && !held && !offline && !isWaiting(note.plan) && (
        <StepBox
          key={`${planKey(note.plan)}/${wholeKey(note.plan, note.plan.on)}`}
          plan={note.plan}
          checks={note.checks}
          notes={note.notes}
          made={note.made}
          version={note.version}
          shortcut={note.planShortcut}
          running={note.running}
          draft={draftAt(drafts, stepsOf(note.plan).find((it) => it.key === note.plan?.on))}
          onDraft={(text) => setDrafts({ ...drafts, [note.plan?.on ?? ""]: text })}
          fresh={unfinished === note.number}
          onChanged={load}
          onClose={close}
        />
      )}
      {note.wiki && (
        <WikiBox
          on={note.wiki}
          note={note}
          pages={pages}
          notes={notes}
          change={async (asked) => {
            await asked.catch(() => {});
            return true;
          }}
          onTurn={turn}
          onClose={close}
        />
      )}
      {!note.plan && !note.wiki && note.project === null && <AddFirst note={note} onAdded={setNote} />}
      {!note.plan && !note.wiki && note.project !== null && (
        <WriteNote
          note={note}
          project={note.project}
          pages={pages?.filter((it) => it.project === note.pagesOf && !it.archived) ?? []}
          drawing={drawing}
          onDraw={() => !resizing && void resize(note.number)}
          onSaved={() => setNote((now) => (now?.number === note.number ? null : now))}
        />
      )}
    </main>
  );
}
