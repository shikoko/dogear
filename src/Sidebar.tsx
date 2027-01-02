import type { ReactNode } from "react";
import type { Listed, Status } from "./api";
import { BarsDots, BookDots, CasesDots, HomeDots, PeopleDots, StatusDots } from "./dots";
import type { Case } from "./caseApi";
import type { Film } from "./filmApi";
import { FilmList } from "./FilmList";
import { AllIcon, PlusIcon } from "./icons";
import { GROUPS } from "./lib/notes";
import type { Round } from "./lib/rounds";
import type { Plan } from "./planApi";
import { PlanList } from "./PlanList";
import { Item } from "./SidebarItem";

export type Overall = "home" | "statistics" | "people";

interface Props {
  /** Which of the pages about all of it is showing, if one is. */
  overall: Overall | null;
  /** How many are in the project. 0 if it's only yours, and null for all the projects together. */
  people: number | null;
  onOverall: (page: Overall) => void;
  /** How many of the wiki's pages are new or changed. Null if it has none at all. */
  wiki: number | null;
  wikiOn: boolean;
  onWiki: () => void;
  /** The project's, or everyone's. */
  cases: Case[];
  casesOn: boolean;
  onCases: () => void;
  /** The project's, or everyone's. */
  notes: Listed[];
  /** Which notes are showing: null for all of them, and undefined while something else is. */
  status: Status | null | undefined;
  onStatus: (status: Status | null) => void;
  /** The project's, or everyone's, in the order to list them. */
  plans: Plan[];
  /** The key of the plan that's showing, or of one in the round that is. "" while you add one, and null while something else is showing. */
  planOn: string | null;
  onPlan: (plan: Plan) => void;
  onRound: (round: Round) => void;
  onAddPlan: () => void;
  /** The project's, or everyone's. */
  films: Film[];
  /** The key of the film that's showing. */
  filmOn: string | null;
  onFilm: (film: Film) => void;
  /** Which project it's about, at the top. */
  children: ReactNode;
}

export function Sidebar({ overall, people, onOverall, wiki, wikiOn, onWiki, cases, casesOn, onCases, notes, status, onStatus, plans, planOn, onPlan, onRound, onAddPlan, children, ...film }: Props) {
  const again = cases.filter((it) => !it.archived && it.state === "again").length;
  return (
    <nav className="sidebar" aria-label="Notebook">
      {children}
      <Item on={overall === "home"} onClick={() => onOverall("home")}>
        <HomeDots /> <b>Home</b>
      </Item>
      <Item on={overall === "statistics"} onClick={() => onOverall("statistics")}>
        <BarsDots /> <b>Statistics</b>
      </Item>
      {people !== null && (
        <Item on={overall === "people"} onClick={() => onOverall("people")}>
          <PeopleDots /> <b>People</b> {people > 0 && <span>{people}</span>}
        </Item>
      )}
      {wiki !== null && (
        <Item on={wikiOn} onClick={onWiki}>
          <BookDots /> <b>Wiki</b> {wiki > 0 && <span title="New or changed">{wiki}</span>}
        </Item>
      )}
      {cases.length > 0 && (
        <Item on={casesOn} onClick={onCases}>
          <CasesDots /> <b>Test cases</b> {again > 0 && <span title="To test again">{again}</span>}
        </Item>
      )}
      <h2>Test plans</h2>
      <PlanList plans={plans} on={planOn} onPlan={onPlan} onRound={onRound} />
      <Item on={planOn === ""} onClick={onAddPlan}>
        <PlusIcon /> <b>Add a plan</b>
      </Item>
      <FilmList films={film.films} notes={notes} on={film.filmOn} onFilm={film.onFilm} />
      <h2>Notes</h2>
      <Item on={status === null} onClick={() => onStatus(null)}>
        <AllIcon /> <b>All</b> <span>{notes.length}</span>
      </Item>
      {GROUPS.map((group) => (
        <Item key={group.status} on={status === group.status} onClick={() => onStatus(group.status)}>
          <StatusDots status={group.status} /> <b>{group.name}</b>{" "}
          <span>{notes.filter((it) => it.note.status === group.status).length}</span>
        </Item>
      ))}
    </nav>
  );
}
