import { useEffect, useRef, useState } from "react";
import type { Shape } from "./DrawOn";
import { onShortcut } from "./api";
import type { Listed } from "./api";
import { PartDots } from "./dots";
import { FilmAnswer } from "./FilmAnswer";
import { deleteFilm, type Film, looksRight, noteOnFilm, openFilmFolder } from "./filmApi";
import { FilmCards } from "./FilmCards";
import { FilmControls } from "./FilmControls";
import { FilmLine } from "./FilmLine";
import { FilmNote } from "./FilmNote";
import { FilmStage } from "./FilmStage";
import { notesOn, pictureAt } from "./lib/films";
import { keepPicture } from "./lib/keepPicture";
import type { Mark } from "./lib/marks";
import { keyOf } from "./lib/notes";
import { FilmVersions } from "./FilmVersions";
import { useFilm } from "./useFilm";
import { useKeys } from "./useKeys";
import "./styles/page-top.css";
import "./styles/checking.css";
import "./styles/before-after.css";
import "./styles/open-note.css";
import "./styles/draw.css";
import "./styles/film-notes.css";
import "./styles/film.css";

interface Props {
  film: Film;
  /** Everyone's. */
  notes: Listed[];
  /** The next film you haven't said anything about. */
  next?: Film | undefined;
  onNext: () => void;
  /** The note to start at, if you came from one. */
  from?: Listed | undefined;
  change: (asked: Promise<void>) => Promise<boolean>;
  onNote: (note: Listed) => void;
}

/** What you're making a note about. */
interface Writing {
  version: number;
  seconds: number;
  frame: number;
  marks: Mark[];
  /** The film's picture, on its way to the app. False if there is none. */
  kept: Promise<boolean>;
}

/** In thousandths of a second. */
const TWICE = 500;

/** A film from Claude: playing it closely, saying what's wrong at a moment of it, or that it looks right. */
export function FilmPage({ film, notes, next, onNext, from, change, onNote }: Props) {
  const [number, setNumber] = useState(film.versions.length);
  /** An older version that's beside it, on the left. */
  const [beside, setBeside] = useState<number | null>(null);
  const [writing, setWriting] = useState<Writing | null>(null);
  const [shape, setShape] = useState<Shape>("circle");
  const [chosen, setChosen] = useState("");
  const videos = useRef(new Map<number, HTMLVideoElement>());
  const saved = useRef(-TWICE);
  const version = film.versions[number - 1];
  const player = useFilm(version?.frame ?? 0);

  const mine = notesOn(film, notes);
  const showing = beside ? [beside, number] : [number];
  const open = mine.find((it) => keyOf(it) === chosen)?.note;
  const isThere = !!open?.film && !player.playing && isSame(player, open.film.seconds);
  /** What you drew only fits the picture it's about. */
  function marksOn(version: number): Mark[] {
    if (writing) return writing.version === version ? writing.marks : [];
    return isThere && open.film?.version === version ? (open.marks ?? []) : [];
  }

  function write(marks: Mark[] = [], on = number) {
    if (writing) return setWriting({ ...writing, marks: [...writing.marks, ...marks] });
    player.pause();
    setChosen("");
    const its = film.versions[on - 1]?.frame || player.frame;
    const frame = its ? pictureAt(player.at, its) + 1 : 0;
    setWriting({ version: on, seconds: player.at, frame, marks, kept: keepPicture(videos.current.get(on)) });
  }

  async function save(text: string) {
    if (!writing) return;
    const { version, seconds, frame, marks, kept } = writing;
    if (!(await change(noteOnFilm(film, { version, seconds, frame }, text, marks, await kept)))) return;
    saved.current = performance.now();
    setWriting(null);
  }

  /** Goes to a note's moment. If it's about an older version, that one comes beside the one you're looking at. */
  function show(note: Listed) {
    const moment = note.note.film;
    if (!moment || writing) return;
    setChosen(keyOf(note));
    if (moment.version > number) setNumber(moment.version);
    if (moment.version < number) setBeside(moment.version);
    player.seek(moment.seconds);
  }

  function choose(version: number) {
    setNumber(version);
    setBeside(beside && version > 1 ? Math.min(beside, version - 1) : null);
    setChosen("");
  }

  const start = useRef(() => {});
  useEffect(() => {
    start.current = () => from && show(from);
  });
  useEffect(() => start.current(), []);

  function onEnter() {
    // Enter pressed twice only saves a note.
    if (!version || performance.now() - saved.current < TWICE) return;
    if (!version.rightAt) void right(true);
    else if (next) onNext();
  }

  const right = (is: boolean) => change(looksRight(film, number, is));
  useKeys(
    writing || !version
      ? null
      : {
          " ": player.toggle,
          arrowleft: () => player.step(-1),
          arrowright: () => player.step(1),
          l: () => player.setLoops(!player.loops),
          m: player.volume.toggle,
          w: () => write(),
          enter: onEnter,
          ...(version.rightAt ? { "ctrl+z": () => void right(false) } : {}),
        },
  );
  // The shortcut for a note works here too: Windows keeps its keys from the page.
  const press = useRef(() => {});
  useEffect(() => {
    press.current = () => version && !writing && write();
  });
  useEffect(() => {
    const listening = onShortcut(() => press.current());
    return () => void listening.then((stop) => stop());
  }, []);

  if (!version) {
    return (
      <main className="open">
        <div className="body">
          <h1>This film can&apos;t be read</h1>
          <p role="alert">{film.unreadable}</p>
        </div>
      </main>
    );
  }
  return (
    <main className={showing.length > 1 ? "film-page two" : "film-page"}>
      <header className="page-top">
        <h1 title={film.title}>{film.title}</h1>
        <FilmVersions count={film.versions.length} number={number} beside={!!beside} onNumber={choose} onBeside={(is) => setBeside(is ? number - 1 : null)} disabled={!!writing} />
      </header>
      {version.look && (
        <p className="look">
          <PartDots kind="see" small /> <span>{version.look}</span>
        </p>
      )}
      <FilmStage
        film={film}
        versions={showing}
        player={player}
        marksOn={marksOn}
        shape={shape}
        writing={writing?.version ?? 0}
        onVideo={(number, video) => void videos.current.set(number, video)}
        onDrawn={(mark, number) => write([mark], number)}
      />
      <div className="film-under">
        {writing ? (
          <FilmNote
            {...writing}
            named={!!beside}
            shape={shape}
            onShape={setShape}
            drawn={writing.marks.length}
            onUndo={() => setWriting({ ...writing, marks: writing.marks.slice(0, -1) })}
            onSave={save}
            onCancel={() => setWriting(null)}
          />
        ) : (
          <>
            <FilmLine player={player} notes={mine.filter((it) => showing.includes(it.note.film?.version ?? 0))} chosen={chosen} onNote={show} />
            <FilmControls player={player} />
            <FilmAnswer
              version={version}
              next={next}
              onRight={(is) => void right(is)}
              onWrong={() => write()}
              onNext={onNext}
              onFolder={() => void change(openFilmFolder(film))}
              onDelete={() => void change(deleteFilm(film))}
            />
          </>
        )}
      </div>
      <FilmCards film={film} notes={mine} number={number} chosen={chosen} onShow={show} onOpen={onNote} />
    </main>
  );
}

const isSame = ({ at, frame }: { at: number; frame: number }, seconds: number) => pictureAt(at, frame) === pictureAt(seconds, frame);
