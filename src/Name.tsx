import { colourOf } from "./lib/people";
import type { Person } from "./peopleApi";
import "./styles/person.css";

/** Somebody, the same way everywhere: a label in their own colour. */
export const Name = ({ person: { number, name } }: { person: Pick<Person, "number" | "name"> }) => (
  <span className={`person person-${colourOf(number)}`}>
    <span>{name}</span>
  </span>
);
