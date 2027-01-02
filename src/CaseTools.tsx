import { ArrangeTools } from "./ArrangeTools";
import type { Case } from "./caseApi";
import { FilterField } from "./FilterField";
import { switched } from "./lib/arrange";
import { type CaseField, type CaseGroup, fitting, grouped } from "./lib/cases";
import type { CaseList, CaseLook } from "./useCaseList";

interface Props {
  list: CaseList;
  look: CaseLook;
  onLook: (next: Partial<CaseLook>) => void;
}

/** In an order of their own. Of anything else, the most common one is first. */
const ORDERED = ["state", "version"];

/** A field's values, with the test cases that have each. */
function valuesOf(all: Case[], field: CaseField): CaseGroup[] {
  const groups = grouped(all, field);
  return ORDERED.includes(field.key) ? groups : groups.sort((a, b) => Number(!a.key) - Number(!b.key) || b.cases.length - a.cases.length);
}

/** The buttons over the test cases: which ones to show, and in which groups and order. */
export function CaseTools({ list: { all, fields, by, wanted }, look, onLook }: Props) {
  const switchOne = (field: CaseField, value: string) => onLook({ wanted: switched(wanted, field.key, value) });
  const looking = fields.flatMap((field) =>
    valuesOf(all, field)
      .filter(({ key }) => wanted[field.key]?.includes(key))
      .map(({ key, name }) => ({ key: `${field.key}/${key}`, words: name, letGo: () => switchOne(field, key) })),
  );
  const orders = [{ key: "title", name: "By title" }, ...fields.map(({ key, name }) => ({ key, name: `By ${name.charAt(0).toLowerCase()}${name.slice(1)}` }))];
  return (
    <ArrangeTools
      groups={fields}
      by={by}
      onBy={(key) => onLook({ by: key })}
      orders={orders}
      order={look.order.by}
      onOrder={(key) => onLook({ order: { by: key, back: look.order.by === key && !look.order.back } })}
      filters={
        <div className="filters">
          {fields.map((field) => {
            // How many you'd see with it, beside whatever else you chose.
            const others = fitting(all, wanted, fields, field);
            const values = valuesOf(all, field).map(({ key, name, cases }) => ({
              key,
              words: name,
              count: cases.filter((it) => others.includes(it)).length,
              on: wanted[field.key]?.includes(key) ?? false,
            }));
            // With only one there's nothing to choose.
            return values.length > 1 || wanted[field.key] ? (
              <FilterField key={field.key} name={field.name} values={values} onSwitch={(key) => switchOne(field, key)} />
            ) : null;
          })}
        </div>
      }
      looking={looking}
    />
  );
}
