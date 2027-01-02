import { type ReactNode, useState } from "react";
import { Chip } from "./Chip";
import { FunnelDots } from "./dots";
import { FilterField } from "./FilterField";
import type { Kind } from "./lib/labels";
import "./styles/arrange.css";

export interface Choice {
  key: string;
  name: string;
}

/** Something to look for that's chosen. */
export interface Looking {
  key: string;
  words: string;
  kind?: Kind | undefined;
  letGo: () => void;
}

interface Props {
  /** What the groups can be by, and the order. */
  groups: Choice[];
  by: Choice;
  onBy: (key: string) => void;
  orders: Choice[];
  order: string;
  onOrder: (key: string) => void;
  /** What there is to look for. */
  filters: ReactNode;
  looking: Looking[];
}

/** The button over a list that opens what to show, and in which groups and order. What you look for stays in sight. */
export function ArrangeTools({ groups, by, onBy, orders, order, onOrder, filters, looking }: Props) {
  const [open, setOpen] = useState(false);
  const choices = (from: Choice[], chosen: string) => from.map(({ key, name }) => ({ key, words: name, on: key === chosen }));
  return (
    <div className="arrange" onKeyDown={(event) => event.key === "Escape" && setOpen(false)}>
      <button type="button" className="quiet with-dots" title="Choose what to show, the groups and the order" aria-expanded={open} onClick={() => setOpen(!open)}>
        <FunnelDots /> <span className="caps">Filter</span>
      </button>
      {open && (
        <div className="filters">
          {filters}
          {groups.length > 1 && <FilterField name="In groups by" values={choices(groups, by.key)} onSwitch={onBy} />}
          <FilterField name="Order" values={choices(orders, order)} onSwitch={onOrder} />
        </div>
      )}
      {!open && looking.length > 0 && (
        <div className="chips">
          {looking.map(({ key, words, kind, letGo }) => (
            <Chip key={key} words={words} kind={kind} on letsGo onClick={letGo} />
          ))}
        </div>
      )}
    </div>
  );
}
