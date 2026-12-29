import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import { type Shape, Tools } from "./DrawOn";
import { LetGo, PLACEHOLDER, Talk } from "./Talk";
import { clock } from "./lib/films";
import { typeIn } from "./lib/typeIn";
import { useSpeaking } from "./useSpeaking";
import { useTalk } from "./useTalk";

interface Props {
  version: number;
  /** Two versions show, so it says which one this is about. */
  named: boolean;
  seconds: number;
  /** Which picture of the film it is, from 1. 0 if that isn't known. */
  frame: number;
  shape: Shape;
  onShape: (shape: Shape) => void;
  /** How many circles and arrows there are. */
  drawn: number;
  onUndo: () => void;
  /** You're through with the film once this is saved. */
  finishes: boolean;
  onSave: (text: string) => Promise<void>;
  onCancel: () => void;
}

/** Where you type what's wrong at a moment of a film, in the place of what plays it. The keys are the note box's. */
export function FilmNote({ version, named, seconds, frame, shape, onShape, drawn, onUndo, finishes, onSave, onCancel }: Props) {
  const [text, setText] = useState("");
  const [saving, setSaving] = useState(false);
  /** How much was typed when something was drawn last. */
  const typed = useRef(0);
  useEffect(() => {
    typed.current = box.current?.value.length ?? 0;
  }, [drawn]);
  const box = useRef<HTMLTextAreaElement>(null);
  const speaks = useSpeaking().now?.stage === "on";
  /** Enter was pressed while you were talking, or before the words were there. */
  const thenSave = useRef(false);
  const talk = useTalk(speaks, (words) => {
    if (!box.current) return;
    // Typing the words shows that you've stopped talking, and that forgets it.
    const saves = thenSave.current;
    typeIn(box.current, words);
    setText(box.current.value);
    if (saves) void save(box.current.value);
  });
  const talking = talk.now !== null;
  useEffect(() => {
    if (!talking) thenSave.current = false;
  }, [talking]);

  async function save(words: string) {
    if (saving || !words.trim()) return;
    setSaving(true);
    await onSave(words);
    setSaving(false);
  }

  function onKey(event: KeyboardEvent) {
    if (event.nativeEvent.isComposing) return;
    // Takes back what you did last. If that was typing, the box does it by itself.
    if (event.key.toLowerCase() === "z" && event.ctrlKey && !event.shiftKey && !event.altKey && drawn > 0 && text.length <= typed.current) {
      event.preventDefault();
      onUndo();
    }
    if (event.key === "Escape" && !event.repeat) onCancel();
    if (event.key !== "Enter" || event.shiftKey) return;
    event.preventDefault();
    thenSave.current = talk.letGo();
    if (!thenSave.current) void save(text);
  }

  return (
    <div className="film-note">
      <div className="typing">
        <div className="words">
          <label>
            <strong>
              {named ? `Version ${version} at` : "At"} {clock(seconds)}
              {frame > 0 && `, frame ${frame}`}
            </strong>
            <textarea
              ref={box}
              autoFocus
              aria-label="What's wrong?"
              placeholder={PLACEHOLDER[talk.now?.stage ?? "opening"]}
              value={text}
              onChange={(event) => setText(event.target.value)}
              onKeyDown={onKey}
            />
          </label>
          {speaks && <Talk talk={talk} typed={text !== ""} />}
        </div>
        <Tools shape={shape} onShape={onShape} />
      </div>
      <footer>
        {talk.now && talk.now.stage !== "writing" ? (
          <span>
            <LetGo of={talk.now.by} />
          </span>
        ) : (
          <button type="button" className="quiet" disabled={saving || talking || !text.trim()} onClick={() => void save(text)}>
            <kbd>Enter</kbd> {finishes ? "Save and finish" : "Save"}
          </button>
        )}
        {talking ? (
          <span>
            <kbd>Esc</kbd> Never mind
          </span>
        ) : (
          <button type="button" className="quiet" onClick={onCancel}>
            <kbd>Esc</kbd> Cancel
          </button>
        )}
        {talk.problem && <span role="alert">{talk.problem}</span>}
        {!talking && (
          <span className="end">
            <button type="button" className="quiet" disabled={drawn === 0} onMouseDown={(event) => event.preventDefault()} onClick={onUndo}>
              <kbd>Ctrl+Z</kbd> Undo
            </button>
          </span>
        )}
      </footer>
    </div>
  );
}
