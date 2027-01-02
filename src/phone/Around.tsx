import { BookDots, CasesDots, HomeDots, PlanDots, StatusDots } from "../dots";
import type { Place } from "./useWay";

const PLACES = [
  { is: "home", name: "Home", picture: <HomeDots /> },
  { is: "notes", name: "Notes", picture: <StatusDots status="check" /> },
  { is: "plans", name: "Plans", picture: <PlanDots /> },
  { is: "wiki", name: "Wiki", picture: <BookDots /> },
  { is: "cases", name: "Cases", picture: <CasesDots /> },
] as const;

/** The menu's places, in a bar at the bottom, where your thumb is. */
export const Around = ({ at, needs, onGo }: { at: Place; needs: Partial<Record<Place, number>>; onGo: (place: Place) => void }) => (
  <nav className="phone-bar" aria-label="Places">
    {PLACES.map(({ is, name, picture }) => (
      <button type="button" key={is} aria-pressed={at === is} onClick={() => onGo(is)}>
        <span className="with-number">
          {picture}
          {!!needs[is] && <em>{needs[is]}</em>}
        </span>
        <b>{name}</b>
      </button>
    ))}
  </nav>
);
