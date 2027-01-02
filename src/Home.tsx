import type { ReactNode } from "react";
import type { Fixed, Listed, Settings, Status } from "./api";
import { BigPicture, NotePicture } from "./BigPicture";
import type { Copied } from "./CopyNew";
import { CopyDots, FilmDots, PartDots, PlanDots, PlayDots, StatusDots } from "./dots";
import { Empty } from "./Empty";
import type { Film } from "./filmApi";
import { byBranch } from "./lib/checking";
import { filmAddress, newest } from "./lib/films";
import { newByProject } from "./lib/notes";
import { canTest, isWaiting, nameOf } from "./lib/plans";
import { lately } from "./lib/statistics";
import { PeopleTile } from "./PeopleTile";
import type { SharedProject } from "./peopleApi";
import { FirstNote } from "./NoNotes";
import type { Plan } from "./planApi";
import "./styles/pixel-button.css";
import "./styles/panels.css";
import "./styles/home.css";

interface Props {
  /** The project's, or everyone's, as the plans and what was fixed. */
  notes: Listed[];
  plans: Plan[];
  /** The film you haven't looked at yet, if there is one. */
  film?: Film | undefined;
  fixed: Fixed[];
  settings: Settings;
  copied: Copied | null;
  onCopy: (notes: Listed[]) => void;
  /** Starts checking, at the first one. */
  onCheck: () => void;
  /** To the new notes. */
  onNew: () => void;
  onPlan: (plan: Plan) => void;
  onFilm: (film: Film) => void;
  /** If others are in the project too. */
  shared?: SharedProject | undefined;
}

/** What needs you now: the next note to check over the whole page, or a film to look at. Under it is what else there is to
    do, and then how it goes. */
export function Home({ notes, plans, film, fixed, settings, copied, onCopy, onCheck, onNew, onPlan, onFilm, shared }: Props) {
  const of = (status: Status) => notes.filter((it) => it.note.status === status);
  const [check, fresh, claude] = [of("check"), of("new"), of("claude")];
  // A message goes to one Claude, so new notes from more than one project aren't copied together.
  const [together, ...others] = newByProject(fresh).map(([, all]) => all);
  const plan = plans.find(canTest);
  const waiting = plan ? undefined : plans.find(isWaiting);
  const week = lately(fixed, 7);

  const toCopy = together && others.length === 0 ? together : null;
  // In Check this, the notes on a branch come one after another, and this is the first.
  const next = byBranch(check)[0]?.notes[0] ?? fresh[0];

  return (
    <main className="home">
      {next && check.length > 0 && (
        <BigPicture key={next.id} {...about(next)} count={check.length} colour="status-check" what="to check">
          <button type="button" className="pixel accent" onClick={onCheck}>
            <span className="caps">Check {check.length === 1 ? "it" : `${check.length} notes`}</span>
          </button>
        </BigPicture>
      )}
      {next && check.length === 0 && (
        <BigPicture key={next.id} {...about(next)} count={fresh.length} colour="status-new" what="new">
          {toCopy ? (
            <button type="button" className="pixel accent" onClick={() => onCopy(toCopy)}>
              <CopyDots /> <span className="caps">Copy {toCopy.length} new for Claude</span>
            </button>
          ) : (
            <button type="button" className="pixel accent" onClick={onNew}>
              <span className="caps">See them</span>
            </button>
          )}
        </BigPicture>
      )}
      {!next && film && (
        <BigPicture behind={<FilmPicture film={film} />} title={film.title} words={newest(film)?.look}>
          <button type="button" className="pixel accent" onClick={() => onFilm(film)}>
            <PlayDots /> <span className="caps">See the film</span>
          </button>
        </BigPicture>
      )}
      {!next && !film && notes.length === 0 && <FirstNote settings={settings} before={fixed.length > 0} part />}
      {!next && !film && notes.length > 0 && (
        <Empty mood="asleep" title="Nothing needs you now" part>
          {claude.length > 0 ? "Claude is still busy." : "Every note is fixed."}
        </Empty>
      )}
      <div className="next-things">
        {plan && (
          <NextThing picture={<PlanDots />} what="Go on with the test plan" name={nameOf(plan)} onClick={() => onPlan(plan)} />
        )}
        {waiting && <NextThing picture={<PartDots kind="wait" />} what="Not ready yet" name={nameOf(waiting)} onClick={() => onPlan(waiting)} />}
        {next && film && <NextThing picture={<FilmDots />} what="See the film" name={film.title} onClick={() => onFilm(film)} />}
        {copied ? (
          <div className="card" role="status">
            <CopyDots />
            <span>
              <small>Copied {copied.count === 1 ? "1 note" : `${copied.count} notes`}</small>
              <strong>Paste {copied.count === 1 ? "it" : "them"} to Claude</strong>
            </span>
          </div>
        ) : (
          check.length > 0 &&
          fresh.length > 0 && (
            <NextThing
              picture={<StatusDots status="new" />}
              what={toCopy ? "Copy for Claude" : "Not with Claude yet"}
              name={fresh.length === 1 ? "1 new note" : `${fresh.length} new notes`}
              onClick={() => (toCopy ? onCopy(toCopy) : onNew())}
            />
          )
        )}
      </div>
      {shared && <PeopleTile shared={shared} plans={plans} />}
      <p className="so-it-goes">
        {claude.length > 0 && (
          <span>
            <StatusDots status="claude" small /> Claude has {claude.length === 1 ? "1 note" : `${claude.length} notes`}.
          </span>
        )}
        {week.length > 0 && (
          <span>
            <StatusDots status="fixed" small /> {week.length} fixed in the last 7 days.
          </span>
        )}
      </p>
    </main>
  );
}

/** One more thing that needs you. All of it is the button. */
const NextThing = ({ picture, what, name, onClick }: { picture: ReactNode; what: string; name: string; onClick: () => void }) => (
  <button type="button" className="card" onClick={onClick}>
    {picture}
    <span>
      <small>{what}</small>
      <strong title={name}>{name.replaceAll("`", "")}</strong>
    </span>
  </button>
);

/** How a film begins. */
function FilmPicture({ film }: { film: Film }) {
  const version = newest(film);
  return version ? <video src={filmAddress(film, version)} preload="auto" muted playsInline aria-hidden="true" tabIndex={-1} /> : null;
}

/** The note that needs you next. */
const about = (listed: Listed) => ({
  behind: <NotePicture listed={listed} />,
  title: listed.unreadable ? "This note can't be read" : listed.note.text,
  words: listed.note.fix,
});
