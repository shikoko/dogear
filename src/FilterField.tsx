import { useState } from "react";
import { Chip } from "./Chip";
import type { Kind } from "./lib/labels";

/** This many are shown at first, as a long list hides what it's about. */
const ROOM = 12;

interface Props {
  name: string;
  /** What there is to choose, and how many you'd see with it. */
  values: { key: string; words: string; kind?: Kind | undefined; count?: number; on: boolean }[];
  onSwitch: (key: string) => void;
}

/** One thing to choose by, with a chip for each of its values. */
export function FilterField({ name, values, onSwitch }: Props) {
  const [all, setAll] = useState(false);
  const room = all || values.length <= ROOM + 1 ? values.length : ROOM;
  return (
    <section aria-label={name}>
      <h2>{name}</h2>
      <div className="chips">
        {values
          .filter((it, at) => at < room || it.on)
          .map(({ key, ...it }) => (
            <Chip key={key} {...it} onClick={() => onSwitch(key)} />
          ))}
        {room < values.length && (
          <button type="button" className="chip quiet" onClick={() => setAll(true)}>
            <span>{values.length - room} more</span>
          </button>
        )}
      </div>
    </section>
  );
}
