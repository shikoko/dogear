import type { Copied } from "./CopyNew";
import type { Fixed, Listed, Settings, Status } from "./api";
import { BigPicture, NotePicture } from "./BigPicture";
import { CopyDots, FilmDots, PlanDots, PlayDots, StatusDots } from "./dots";
import { Empty } from "./Empty";
import type { Film } from "./filmApi";
import { byBranch } from "./lib/checking";
import { filmAddress, newest } from "./lib/films";
import { nothingElse } from "./lib/locks";
import { newByProject, when } from "./lib/notes";
import { canTest, isWaiting, keyOf as planKey } from "./lib/plans";
import { lately } from "./lib/statistics";
import { Lights } from "./Lights";
import { PeopleTile } from "./PeopleTile";
import type { SharedProject } from "./peopleApi";
import { FirstNote } from "./NoNotes";
import type { Plan } from "./planApi";
import { Tile } from "./Tile";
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
  onStatus: (status: Status) => void;
  /** Opens the plan, at a step if you chose one. */
  onPlan: (plan: Plan, step?: string) => void;
  onAddPlan: () => void;
  onFilm: (film: Film) => void;
  onStatistics: () => void;
  /** If others are in the project too. */
  shared?: SharedProject | undefined;
}

/** What needs you now: the next note to check over the whole page, or a film to look at, and under it the test plan, the
    new notes, the ones Claude has, and what got fixed. */
export function Home({ notes, plans, film, fixed, settings, copied, onCopy, onStatus, onPlan, onAddPlan, onFilm, onStatistics, shared }: Props) {
  const of = (status: Status) => notes.filter((it) => it.note.status === status);
  const [check, fresh, claude] = [of("check"), of("new"), of("claude")];
  // A message goes to one Claude, so new notes from more than one project aren't copied together.
  const [together, ...others] = newByProject(fresh).map(([, all]) => all);
  const plan = plans.find(canTest);
  const waiting = plan ? undefined : plans.find(isWaiting);
  const week = lately(fixed, 7);
  const since = sinceWhen(claude);

  const toCopy = together && others.length === 0 ? together : null;
  // In Check this, the notes on a branch come one after another, and this is the first.
  const next = byBranch(check)[0]?.notes[0] ?? fresh[0];

  return (
    <main className="home">
      {next && check.length > 0 && (
        <BigPicture key={next.id} {...about(next)} count={check.length} colour="status-check" what="to check">
          <button type="button" className="pixel accent" onClick={() => onStatus("check")}>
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
            <button type="button" className="pixel accent" onClick={() => onStatus("new")}>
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
      <div className="tiles">
        <Tile className="plan-tile" picture={<PlanDots />} name="Test plan">
          {plan ? (
            <>
              <h3 title={plan.title}>{plan.title || plan.name}</h3>
              <Lights key={planKey(plan)} plan={plan} on={plan.on} onStep={(step) => onPlan(plan, step)} />
              <button type="button" className="pixel" onClick={() => onPlan(plan)}>
                <span className="caps">Go on</span>
              </button>
            </>
          ) : waiting ? (
            <>
              <h3 title={waiting.title}>{waiting.title || waiting.name}</h3>
              <p>Not ready yet: {waiting.notReady}</p>
              <button type="button" className="pixel" onClick={() => onPlan(waiting)}>
                <span className="caps">See it</span>
              </button>
            </>
          ) : (
            <>
              <p>{plans.length > 0 ? nothingElse(plans, "Everything is tested.") : "What Claude wants you to test."}</p>
              <button type="button" className="pixel" onClick={onAddPlan}>
                <span className="caps">Add a plan</span>
              </button>
            </>
          )}
        </Tile>
        {shared && <PeopleTile shared={shared} plans={plans} />}
        {next && film && (
          <Tile className="film-tile" picture={<FilmDots />} name="Film">
            <h3 title={film.title}>{film.title}</h3>
            <button type="button" className="pixel" onClick={() => onFilm(film)}>
              <span className="caps">See it</span>
            </button>
          </Tile>
        )}
        <Tile picture={<StatusDots status="new" />} name="New" colour="status-new" count={fresh.length}>
          {copied ? (
            <p role="status">Copied {copied.count}. Paste {copied.count === 1 ? "it" : "them"} to Claude.</p>
          ) : toCopy && check.length > 0 ? (
            <button type="button" className="pixel" title="Copy the new notes, to paste to Claude" onClick={() => onCopy(toCopy)}>
              <CopyDots /> <span className="caps">Copy</span>
            </button>
          ) : (
            fresh.length > 0 && (
              <button type="button" className="pixel" onClick={() => onStatus("new")}>
                <span className="caps">See them</span>
              </button>
            )
          )}
        </Tile>
        <Tile picture={<StatusDots status="claude" />} name="With Claude" colour="status-claude" count={claude.length}>
          {since && <p>Since {since}</p>}
        </Tile>
        <Tile picture={<StatusDots status="fixed" />} name="Last 7 days" colour="status-fixed" count={week.length}>
          <button type="button" className="pixel" onClick={onStatistics}>
            <span className="caps">Statistics</span>
          </button>
        </Tile>
      </div>
    </main>
  );
}

/** Since when Claude has had the oldest one. Empty if Dogear doesn't know. */
function sinceWhen(claude: Listed[]): string {
  const first = claude.flatMap(({ note }) => note.moved?.filter(({ to }) => to === "claude").at(-1)?.at ?? []).sort()[0];
  const said = first ? when(first) : "";
  return said === "Yesterday" ? "yesterday" : said;
}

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
