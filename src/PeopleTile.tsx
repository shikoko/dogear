import { PeopleDots, WarningDots } from "./dots";
import { doing, lastHere, onTheirPc } from "./lib/people";
import { inList } from "./lib/plans";
import { Name } from "./Name";
import type { SharedProject } from "./peopleApi";
import type { Plan } from "./planApi";
import { Tile } from "./Tile";
import "./styles/by.css";

/** As many as there's room for. */
const SHOWN = 3;

interface Props {
  shared: SharedProject;
  /** The project's. */
  plans: Plan[];
}

/** On Home: what the others are testing, and whose app is older than what they could have. */
export function PeopleTile({ shared, plans }: Props) {
  const others = doing(shared, plans);
  if (others.length === 0) return null;
  return (
    <Tile className="people-tile" picture={<PeopleDots />} name="People">
      <ul>
        {others.slice(0, SHOWN).map(({ member, person, on }) => {
          const pc = onTheirPc(member.pc);
          return (
            <li key={person.number}>
              <Name person={person} /> <span title={on && inList(on)}>{on ? inList(on) : lastHere(member)}</span>
              {pc.isBehind && (
                <small title={pc.words}>
                  <WarningDots /> <span>{pc.short}</span>
                </small>
              )}
            </li>
          );
        })}
      </ul>
    </Tile>
  );
}
