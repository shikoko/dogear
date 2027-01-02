import { useState } from "react";
import type { Writing } from "./Additions";
import * as api from "./api";
import { SameHere, Seers } from "./By";
import { Crumb } from "./Crumb";
import { CopyDots, StatusDots } from "./dots";
import { PencilIcon, PlusIcon } from "./icons";
import { answered, sentBack } from "./lib/checking";
import { copyText } from "./lib/clipboard";
import { forClaude } from "./lib/notes";
import { wayThere } from "./lib/there";
import { NoteDetails } from "./NoteDetails";
import { NoteMore } from "./NoteMore";
import { Pictures } from "./Pictures";
import type { Plan } from "./planApi";
import { StatusLabel } from "./StatusLabel";
import { Steer, type Steps } from "./Steer";
import { TakeMeThere } from "./TakeMeThere";
import { TestedBy } from "./Taken";
import { Tries } from "./Tries";
import { useKeys } from "./useKeys";
import { useShot } from "./useShot";
import { WordsBox } from "./WordsBox";
import "./styles/open-note.css";
import "./styles/one-note.css";
import "./styles/pixel-button.css";

interface Props {
  listed: api.Listed;
  /** The parts of the app that its project's notes are about. */
  parts: string[];
  /** The plan that somebody else is testing it in. */
  testing?: Plan | undefined;
  change: (asked: Promise<void>) => Promise<boolean>;
  /** The versions of the apps that are running. */
  running: api.Running[];
  /** Goes to the film the note is about, if there is one. */
  onFilm?: (() => void) | undefined;
  /** You've just sent it back, which copied it. */
  given: boolean;
  /** Whether you're typing something in it. */
  onTyping?: (typing: boolean) => void;
  onDelete: () => void;
  /** Which one it is in the list you opened it from, and the ones before and after it. */
  steps?: Steps | undefined;
}

/** A note that's new, with Claude or fixed: what you saw, what you said, and what to do next. */
export function OpenNote({ listed, parts, testing, change, running, onFilm, given, onTyping, onDelete, steps }: Props) {
  const { note, unreadable } = listed;
  const [copied, setCopied] = useState(given && sentBack(listed));
  const [writing, setWritten] = useState<Writing | null>(null);
  const shot = useShot();
  useKeys(writing === null ? { arrowleft: () => steps?.onBefore?.(), arrowright: () => steps?.onAfter?.() } : null);

  function setWriting(what: Writing | null) {
    setWritten(what);
    onTyping?.(what !== null);
  }

  /** Copies first: a note that says it's with Claude must have been given to it. */
  async function copy() {
    setCopied(await change(copyText(forClaude([listed])).then(() => api.givenToClaude(listed))));
  }

  async function save(text: string) {
    if (writing === null) return;
    const before = writing === "words" ? note.text : writing === "more" ? "" : note.added?.[writing]?.text;
    if (text.trim() !== before) {
      const saved = writing === "words" ? api.editNote(listed, text) : writing === "more" ? api.addToNote(listed, text) : api.editAdded(listed, writing, text);
      if (!(await change(saved))) return;
      setCopied(false);
    }
    setWriting(null);
  }
  // A closed note stays as it is.
  const open = !unreadable && (note.status === "new" || note.status === "claude");
  const edit = open || writing !== null ? { writing, onWrite: setWriting, onSave: save } : undefined;
  const long = note.text.length > 90;

  return (
    <>
      <Crumb>{steps && <Steer {...steps} still={writing !== null} />}</Crumb>
      <main className="one-note">
        <Pictures listed={listed} shot={shot} />
        <div className="body">
          <div className="where">
            <StatusLabel status={note.status} />
            <Seers listed={listed} />
          </div>
          {writing === "words" ? (
            <WordsBox said={note.text} asks="What's wrong?" size={long ? "long" : "title"} onSend={save} onCancel={() => setWriting(null)}>
              <span className="caps">Save</span>
            </WordsBox>
          ) : (
            <h1 className={long ? "long" : undefined}>{unreadable ? "This note can't be read" : note.text}</h1>
          )}
          {unreadable && <p role="alert">{unreadable}</p>}
          {note.problem && <p className="missing">{note.problem}</p>}
          <Tries listed={listed} edit={edit} />
          {writing === "more" && (
            <WordsBox asks="What else?" onSend={save} onCancel={() => setWriting(null)}>
              <span className="caps">Add</span>
            </WordsBox>
          )}
          {note.fix && (
            <section>
              <h2>What Claude changed</h2>
              <p>{note.fix}</p>
            </section>
          )}
          <NoteDetails listed={listed} parts={parts} running={[]} change={change} onFilm={onFilm} branch={note.fixBranch} shot={shot} />
        </div>
        {writing === null && (
          <div className="answer">
            <div className="actions">
              {testing && answered(listed) && <TestedBy plan={testing} />}
              {open && (
                <button type="button" className={note.status === "new" || note.unread ? "pixel accent" : "pixel"} onClick={() => void copy()}>
                  <CopyDots /> <span className="caps">{note.status === "new" ? "Copy for Claude" : "Copy again"}</span>
                </button>
              )}
              {open && <SameHere listed={listed} change={change} />}
              {answered(listed) && !testing && (
                <button type="button" className="pixel" title="Put it back in Check this" onClick={() => void change(api.checkAgain(listed))}>
                  <StatusDots status="check" /> <span className="caps">Check again</span>
                </button>
              )}
              {note.status === "claude" && (copied || note.unread) && (
                <span role="status">{copied ? "Copied. Paste it to Claude." : "Claude hasn't read your change yet."}</span>
              )}
              <span className="tail">
                <TakeMeThere way={wayThere(listed, running)} change={change} />
                <NoteMore listed={listed} change={change} onDelete={onDelete}>
                  {open && (
                    <>
                      <button type="button" onClick={() => setWriting("words")}>
                        <PencilIcon /> Change what you said
                      </button>
                      <button type="button" onClick={() => setWriting("more")}>
                        <PlusIcon /> Add to this note
                      </button>
                    </>
                  )}
                </NoteMore>
              </span>
            </div>
          </div>
        )}
      </main>
    </>
  );
}
