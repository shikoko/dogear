import type { Listed } from "./api";
import { ArrangeTools } from "./ArrangeTools";
import { Filters } from "./Filters";
import { SORTS, switched, type Wanted, without } from "./lib/arrange";
import { type Field, helps, isLabel } from "./lib/facts";
import { kindOf, valuesOf } from "./lib/labels";
import type { Arranged } from "./useArranged";

interface Props {
  /** The notes there would be without a filter. */
  notes: Listed[];
  fields: Field[];
  arranged: Arranged;
  /** What the groups are by, if there are any. */
  by: Field | undefined;
  /** What you look for, as far as there is any. */
  wanted: Wanted;
}

/** The notes on a page stand at the same place already. */
const NONE = { key: "status", name: "No groups" };
const ORDERS = SORTS.map(({ sort, name }) => ({ key: sort, name }));

/** The button over the notes: which ones to show, and in which groups and order. */
export function Arrange({ notes, fields, by, arranged, wanted }: Props) {
  const { sort, onBy, onSort, onWanted } = arranged;
  const looking = fields.flatMap((field) =>
    valuesOf(notes, field.of)
      .filter((it) => wanted[field.key]?.includes(it.key))
      .map((value) => ({
        key: `${field.key}/${value.key}`,
        words: value.words || without(field),
        kind: field.key === "kind" && value.notes[0] ? kindOf(value.notes[0].note) : undefined,
        letGo: () => onWanted(switched(wanted, field.key, value.key)),
      })),
  );
  return (
    <ArrangeTools
      groups={[NONE, ...fields.filter((it) => it === by || isLabel(it) || (!it.more && helps(it, notes)))]}
      by={by ?? NONE}
      onBy={onBy}
      orders={ORDERS}
      order={sort}
      onOrder={(key) => onSort(SORTS.find((it) => it.sort === key)?.sort ?? "newest")}
      filters={<Filters notes={notes} fields={fields} wanted={wanted} onWanted={onWanted} />}
      looking={looking}
    />
  );
}
