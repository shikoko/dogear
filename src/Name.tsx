import { LockDots } from "./dots";
import { colourOf } from "./lib/people";
import type { Person } from "./peopleApi";
import "./styles/person.css";

interface Props {
  person: Pick<Person, "number" | "name">;
  /** It's you, where what you're called wouldn't say more. */
  you?: boolean;
  /** What it's on is locked for the others. */
  locks?: boolean;
}

/** Somebody, the same way everywhere: a label in their own colour. */
export const Name = ({ person: { number, name }, you = false, locks = false }: Props) => (
  <span className={`person person-${colourOf(number)}`}>
    {locks && <LockDots small />}
    <span>{you ? "You" : name}</span>
  </span>
);
