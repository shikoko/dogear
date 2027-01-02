import type { ReactNode } from "react";
import { BarsDots, BookDots, CasesDots, FilmDots, HomeDots, PeopleDots, PlanDots, StatusDots } from "./dots";
import { Item } from "./SidebarItem";
import type { Place } from "./usePlaces";

interface PlaceInMenu {
  is: Place;
  name: string;
  picture: ReactNode;
  /** What its number counts: the ones that need you. */
  needs?: string;
}

const PLACES: PlaceInMenu[] = [
  { is: "home", name: "Home", picture: <HomeDots /> },
  { is: "notes", name: "Notes", picture: <StatusDots status="check" />, needs: "To check" },
  { is: "plans", name: "Test plans", picture: <PlanDots />, needs: "To test" },
  { is: "films", name: "Films", picture: <FilmDots />, needs: "To look at" },
  { is: "wiki", name: "Wiki", picture: <BookDots />, needs: "New or changed" },
  { is: "cases", name: "Test cases", picture: <CasesDots />, needs: "To test again" },
];

/** You don't go there every day, so they're at the bottom. */
const SELDOM: PlaceInMenu[] = [
  { is: "people", name: "People", picture: <PeopleDots /> },
  { is: "statistics", name: "Statistics", picture: <BarsDots /> },
];

export const nameOfPlace = (place: Place) => [...PLACES, ...SELDOM].find((it) => it.is === place)?.name ?? "";

interface Props {
  /** Where you are. Null while something else has the page. */
  at: Place | null;
  /** The places that there are. One with nothing in it isn't there. */
  places: Place[];
  /** How many things need you in each. */
  needs: Partial<Record<Place, number>>;
  onGo: (place: Place) => void;
  /** Which project it's about, at the top. */
  children: ReactNode;
}

/** The menu: where you can go, and nothing else. What's in a place is on its page. */
export function Sidebar({ at, places, needs, onGo, children }: Props) {
  const item = ({ is, name, picture, needs: what }: PlaceInMenu) => (
    <Item key={is} on={at === is} onClick={() => onGo(is)}>
      {picture} <b>{name}</b> {!!needs[is] && <span title={what}>{needs[is]}</span>}
    </Item>
  );
  const there = ({ is }: PlaceInMenu) => places.includes(is);
  return (
    <nav className="sidebar places" aria-label="Notebook">
      {children}
      {PLACES.filter(there).map(item)}
      <div className="seldom">{SELDOM.filter(there).map(item)}</div>
    </nav>
  );
}
