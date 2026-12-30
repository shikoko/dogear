import type { ReactNode } from "react";
import type { Listed } from "./api";
import { CopyButton } from "./CopyButton";
import { useNameOf } from "./useNameOf";
import { appName, buildOf, dayAndTime, levelOf, positionOf } from "./lib/details";
import { areaOf, framesOf, frameTimesOf, lookingAtOf, weatherOf } from "./lib/facts";
import { momentOf } from "./lib/films";
import { KEPT_DAYS, keptUntil } from "./lib/notes";
import "./styles/details.css";

interface RowProps {
  name: string;
  /** All of it, for when you point at it. */
  full?: string;
  children: ReactNode;
}

/** One detail. There's no row for what isn't known. */
const Row = ({ name, full, children }: RowProps) =>
  children ? (
    <>
      <dt>{name}</dt>
      <dd title={full}>{children}</dd>
    </>
  ) : null;

interface Props {
  listed: Listed;
  /** Goes to the film the note is about. Nothing if the film isn't there any more. */
  onFilm?: (() => void) | undefined;
}

/** Where and when a note was made. */
export function Details({ listed, onFilm }: Props) {
  const { note } = listed;
  const name = useNameOf()(listed.project);
  const [level, position, build] = [levelOf(note), positionOf(note), buildOf(note)];
  const until = keptUntil(note);
  const [area, lookingAt, weather, frames] = [areaOf(note), lookingAtOf(note), weatherOf(note), framesOf(note)];
  const there = level || area || lookingAt || weather || position;
  const few = !there && !build && !frames && !note.branch && !until;
  return (
    <div className={few ? "details few" : "details"}>
      <dl>
        {note.film ? (
          <Row name="Film">
            {onFilm ? (
              <button type="button" className="words-only" title="Show it there" onClick={onFilm}>
                {momentOf(note.film)}
              </button>
            ) : (
              momentOf(note.film)
            )}
          </Row>
        ) : (
          <Row name="App" full={note.window || undefined}>
            {appName(listed, name)}
          </Row>
        )}
        <Row name="When" full={note.at && new Date(note.at).toLocaleString()}>
          {note.at && dayAndTime(note.at)}
        </Row>
        <Row name={build ? "Build" : "Branch"} full={typeof note.place?.commit === "string" ? note.place.commit : undefined}>
          {(build || note.branch) && <code>{[build, note.branch].filter(Boolean).join(" on ")}</code>}
        </Row>
        <Row name="Frames" full={frameTimesOf(note) || undefined}>
          {frames && <span className={frames.slow ? "slow" : undefined}>{frames.words}</span>}
        </Row>
        <Row name="Kept" full={`It goes to the Recycle Bin ${KEPT_DAYS} days after you marked it fixed.`}>
          {until && `Until ${until}`}
        </Row>
      </dl>
      {there && (
        <dl>
          {area ? <Row name="Place">{area}</Row> : <Row name="Level">{level}</Row>}
          <Row name="Looking at">{lookingAt}</Row>
          <Row name="Weather">{weather}</Row>
          <Row name="Position">
            {position && (
              <>
                <code>{position}</code> <CopyButton key={position} text={position} what="the position" />
              </>
            )}
          </Row>
        </dl>
      )}
    </div>
  );
}
