import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import * as api from "./api";
import { BoxKey } from "./BoxKey";
import { BoxPages } from "./BoxPages";
import { BookDots } from "./dots";
import { Canvas, type Shape, SmallPicture, Tools } from "./DrawOn";
import { Foot } from "./Foot";
import type { Mark, Size } from "./lib/marks";
import { typeIn } from "./lib/typeIn";
import { Tags } from "./Tags";
import { LetGo, PLACEHOLDER, Talk } from "./Talk";
import { useTalk } from "./useTalk";
import { choosePage, noteIsAbout, type Page } from "./wikiApi";
import "./styles/note.css";

/** How much room the picture has in the small box, with and without the video's pictures under it. */
const small = (strip: boolean): Size => [204, strip ? 138 : 171];

interface Props {
  note: api.NoteView;
  project: string;
  /** The ones that it can belong to. They're only there while you choose one. */
  pages: Page[];
  /** The picture is large, to draw on. */
  drawing: boolean;
  onDraw: () => void;
  onSaved: () => void;
}

/** A note while you type it, with its picture beside it. */
export function WriteNote({ note, project, pages, drawing, onDraw, onSaved }: Props) {
  const [text, setText] = useState("");
  const [problem, setProblem] = useState("");
  const [saving, setSaving] = useState(false);
  const [shape, setShape] = useState<Shape>("circle");
  /** What's drawn, each with how much was typed by then. */
  const [drawn, setDrawn] = useState<{ mark: Mark; typed: number }[]>([]);
  const marks = drawn.map((it) => it.mark);
  const strip = note.video && note.strip.length > 0;
  const size = note.pictureSize;
  // While recording is paused there's neither an image nor a video.
  const something = note.picture !== "" || note.strip.length > 0;

  const box = useRef<HTMLTextAreaElement>(null);
  /** Enter was pressed while you were talking, or before the words were there. */
  const thenSave = useRef(false);
  const talk = useTalk(note.talk && !note.choosing, (words) => {
    if (!box.current) return;
    // Typing the words shows that you've stopped talking, and that forgets it.
    const saves = thenSave.current;
    typeIn(box.current, words);
    setText(box.current.value);
    if (saves) void save(box.current.value);
  });
  const talking = talk.now !== null;
  const letGo = talk.now && talk.now.stage !== "writing" && <LetGo of={talk.now.by} />;
  useEffect(() => {
    if (!talking) thenSave.current = false;
  }, [talking]);

  async function save(words: string) {
    if (saving) return;
    setSaving(true);
    try {
      await api.saveNote(words, marks);
      onSaved();
    } catch (reason) {
      setProblem(String(reason));
      setSaving(false);
    }
  }

  const undo = () => setDrawn((before) => before.slice(0, -1));

  function onKey(event: KeyboardEvent) {
    const last = drawn.at(-1);
    // Takes back what you did last. If that was typing, the box does it by itself.
    if (event.key.toLowerCase() === "z" && event.ctrlKey && !event.shiftKey && !event.altKey && last && text.length <= last.typed) {
      event.preventDefault();
      undo();
      return;
    }
    // While composing (Japanese, say), Enter picks a word.
    if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) return;
    event.preventDefault();
    thenSave.current = talk.letGo();
    if (!thenSave.current) void save(text);
  }

  // Once you've chosen its page, you go on where you were.
  useEffect(() => {
    if (!note.choosing) box.current?.focus();
  }, [note.choosing]);

  return (
    <>
      {note.choosing && <ChoosePage note={note} pages={pages} />}
      <div className="middle" hidden={note.choosing}>
        {something && !(drawing && size) && (
          <div className="window">
            {note.picture && size && (
              <SmallPicture picture={note.picture} size={size} marks={marks} box={small(strip)} onOpen={onDraw} />
            )}
            <Tags image={note.picture !== ""} video={strip} seconds={note.seconds} />
          </div>
        )}
        {drawing && size && (
          <Canvas
            picture={note.picture}
            size={size}
            marks={marks}
            shape={shape}
            onDrawn={(mark) => setDrawn((before) => [...before, { mark, typed: text.length }])}
          />
        )}
        <div className="typing">
          <About note={note} project={project} />
          <textarea
            ref={box}
            autoFocus
            aria-label="What's wrong?"
            placeholder={PLACEHOLDER[talk.now?.stage ?? "opening"]}
            value={text}
            onChange={(event) => setText(event.target.value)}
            onKeyDown={onKey}
          />
          {note.talk && <Talk talk={talk} typed={text !== ""} />}
        </div>
        {drawing && <Tools shape={shape} onShape={setShape} />}
      </div>
      {strip && !drawing && !note.choosing && (
        <div className="strip" aria-hidden="true">
          {note.strip.map((picture, index) => (
            <img key={index} src={picture} alt="" />
          ))}
        </div>
      )}
      {!note.choosing && (
        <Foot
          shortcut={note.shortcut}
          problem={problem || talk.problem || note.problem}
          enter="Save"
          instead={letGo || undefined}
          escape={talking ? "Never mind" : drawing ? "Back to the small box" : note.back ? "Back" : "Close"}
        >
          {drawing && !talking && (
            <button
              type="button"
              className="switch"
              disabled={marks.length === 0}
              onMouseDown={(event) => event.preventDefault()}
              onClick={undo}
            >
              <kbd>Ctrl+Z</kbd> Undo
            </button>
          )}
          {something && !talking && <Switch note={note} />}
        </Foot>
      )}
    </>
  );
}

/** The step the note is about, or else its app. If it can be about either, the plan's shortcut goes from one to the other,
 *  and a click does the same. The wiki's shortcut chooses the page that it belongs to. */
function About({ note, project }: { note: api.NoteView; project: string }) {
  const step = note.step.split(" of ")[0]?.toLowerCase();
  return (
    <div className="about">
      <strong title={note.window}>{note.step && !note.aside ? note.step : project}</strong>
      {step && !note.wrong && <BoxKey name={note.planShortcut} words={note.aside ? `It's about ${step}` : "Not about it"} onClick={() => void api.switchAbout()} />}
      {note.pagesOf && (
        <BoxKey
          name={note.wikiShortcut}
          words={
            <span className={note.page ? "its-page" : undefined}>
              {note.page && <BookDots small />}
              <span>{note.page ? note.pageTitle || note.page : "Add a page"}</span>
            </span>
          }
          title={note.page ? "The note belongs to this page. Choose another one, or none." : "Choose the page that the note belongs to"}
          onClick={() => void choosePage(true)}
        />
      )}
    </div>
  );
}

/** The pages that the note can belong to, in the place of what you typed. That's still there after. */
const ChoosePage = ({ note, pages }: Pick<Props, "note" | "pages">) => (
  <>
    <div className="middle">
      <div className="now on-wiki">
        <strong>
          <span>The page that this note belongs to</span>
        </strong>
        <div className="what">
          <div className="all">
            <BoxPages pages={pages} area={note.area} of={note.page} onPick={(name) => void noteIsAbout(name)} />
          </div>
        </div>
      </div>
    </div>
    <Foot shortcut={note.wikiShortcut} problem="" enter="Choose" escape="Back" />
  </>
);

/** What pressing the shortcut again does, or the other shortcut. A click does the same. */
function Switch({ note }: { note: api.NoteView }) {
  return (
    <button
      type="button"
      className="switch"
      // Keeps the caret where you're typing.
      onMouseDown={(event) => event.preventDefault()}
      onClick={() => void api.switchNote()}
    >
      <kbd>{note.shortcut}</kbd> {note.again && "again "}
      {note.video ? "for only an image" : "to add a video"}
    </button>
  );
}
