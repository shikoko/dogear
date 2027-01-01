import { useState } from "react";
import type { Listed } from "./api";
import { FilterField } from "./FilterField";
import { fitting, switched, type Wanted, without } from "./lib/arrange";
import { type Field, helps, isLabel } from "./lib/facts";
import { kindOf, valuesOf } from "./lib/labels";

interface Props {
  /** All of the notes there are to choose from. */
  notes: Listed[];
  fields: Field[];
  wanted: Wanted;
  onWanted: (wanted: Wanted) => void;
}

/** What to look for: a kind, a part of the app, or something that the app said. */
export function Filters({ notes, fields, wanted, onWanted }: Props) {
  const [more, setMore] = useState(() => fields.some((it) => it.more && wanted[it.key]));
  const helpful = fields.filter((it) => wanted[it.key] || (isLabel(it) ? notes.some(({ note }) => it.of(note)) : helps(it, notes)));
  const shown = helpful.filter((it) => more || !it.more);

  return (
    <div className="filters">
      {!helpful.some(isLabel) && <p>Claude adds a kind and a part when it looks at your notes. Then you can choose them here.</p>}
      {shown.map((field) => {
        // How many you'd see with it, beside whatever else you chose.
        const others = fitting(notes, wanted, fields, field);
        const now = wanted[field.key] ?? [];
        // Notes without labels have neither, so they're only listed once.
        const values = valuesOf(notes, field.of)
          .filter((it) => it.key || field.key === "part")
          .map((it) => ({
            key: it.key,
            words: it.words || without(field),
            kind: field.key === "kind" && it.notes[0] ? kindOf(it.notes[0].note) : undefined,
            count: it.notes.filter((note) => others.includes(note)).length,
            on: now.includes(it.key),
          }));
        return <FilterField key={field.key} name={field.name} values={values} onSwitch={(key) => onWanted(switched(wanted, field.key, key))} />;
      })}
      {!more && helpful.some((it) => it.more) && (
        <button type="button" className="chip quiet" onClick={() => setMore(true)}>
          <span>More from the app</span>
        </button>
      )}
    </div>
  );
}
