import type { Listed } from "./api";
import { StepDots } from "./dots";
import type { Film } from "./filmApi";
import { Folded } from "./Folded";
import { filmAddress, keyOf, newest, notesOn, standing } from "./lib/films";
import { useNameOf } from "./useNameOf";
import { useScroll } from "./useScroll";
import "./styles/list-page.css";
import "./styles/page-cards.css";
import "./styles/page-top.css";

interface Props {
  /** The one that came last first. */
  films: Film[];
  notes: Listed[];
  /** They're from more than one project, so each says which. */
  mixed: boolean;
  onFilm: (film: Film) => void;
}

/** The films from Claude. The ones that you're through with are folded under the others. */
export function FilmsPage({ films, notes, mixed, onFilm }: Props) {
  const scroll = useScroll("films");
  const over = films.filter((it) => ["right", "wrong"].includes(standing(it, notes)));
  const left = films.filter((it) => !over.includes(it));
  const card = (film: Film) => <FilmCard key={keyOf(film)} film={film} notes={notes} mixed={mixed} onOpen={() => onFilm(film)} />;
  return (
    <main className="list-page" ref={scroll}>
      <header className="page-top">
        <h1>Films</h1>
      </header>
      {left.length > 0 ? <div className="page-cards">{left.map(card)}</div> : <p className="kept">You&apos;ve looked at every film.</p>}
      <div className="archive in-cards">
        <Folded name="Finished">{over.map(card)}</Folded>
      </div>
    </main>
  );
}

interface CardProps {
  film: Film;
  notes: Listed[];
  mixed: boolean;
  onOpen: () => void;
}

/** How a film begins, and what you said about it. */
function FilmCard({ film, notes, mixed, onOpen }: CardProps) {
  const nameOf = useNameOf();
  const version = newest(film);
  const stands = standing(film, notes);
  const noted = notesOn(film, notes).length;
  return (
    <button type="button" className="card" onClick={onOpen}>
      <span className="page-picture">{version && <video src={filmAddress(film, version)} preload="metadata" muted playsInline tabIndex={-1} aria-hidden="true" />}</span>
      <span className="words">
        <small>
          {stands === "look" && <span className="to-see">New</span>}
          {stands === "noted" && <span>{noted === 1 ? "1 note" : `${noted} notes`}</span>}
          {stands === "right" && <StepDots kind="done" small />}
          {stands === "wrong" && <StepDots kind="wrong" small />}
          <span>{{ look: "", noted: "", right: "Looks right", wrong: "Needs changes" }[stands]}</span>
          <span>Version {film.versions.length}</span>
          {mixed && <span>{nameOf(film.project)}</span>}
        </small>
        <strong>{film.title}</strong>
      </span>
    </button>
  );
}
