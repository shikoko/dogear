import { FilmDots, StepDots } from "./dots";
import type { Film } from "./filmApi";
import { Folded } from "./Folded";
import { keyOf, notesOn, standing } from "./lib/films";
import type { Listed } from "./api";
import { Over } from "./PlanSigns";
import { Item } from "./SidebarItem";

interface Props {
  /** The one that came last first. */
  films: Film[];
  notes: Listed[];
  /** The key of the film that's showing. */
  on: string | null;
  onFilm: (film: Film) => void;
}

/** The films in the sidebar. The ones that you're through with are folded under the others. */
export function FilmList({ films, notes, on, onFilm }: Props) {
  if (films.length === 0) return null;
  // The one you're looking at stays where it is.
  const over = films.filter((it) => ["right", "wrong"].includes(standing(it, notes)) && keyOf(it) !== on);
  const item = (it: Film) => (
    <Item key={keyOf(it)} on={keyOf(it) === on} onClick={() => onFilm(it)}>
      <FilmDots /> <b title={it.title}>{it.title}</b> <Ends film={it} notes={notes} />
    </Item>
  );
  return (
    <>
      <h2>Films</h2>
      {films.filter((it) => !over.includes(it)).map(item)}
      <Folded name="Finished">{over.map(item)}</Folded>
    </>
  );
}

/** What's at the end of its row: what you said about it, or how many notes you made on it so far. One you haven't looked at
 *  yet says so. */
function Ends({ film, notes }: { film: Film; notes: Listed[] }) {
  const stands = standing(film, notes);
  if (stands === "right") return <Over whole />;
  if (stands === "wrong") {
    return (
      <span title="Needs changes">
        <StepDots kind="wrong" small />
      </span>
    );
  }
  if (stands === "look") return <span className="to-see">New</span>;
  return <span title="Your notes on it">{notesOn(film, notes).length}</span>;
}
