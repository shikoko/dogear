import { type FocusEvent, type ReactNode, useState } from "react";
import { Chip } from "./Chip";
import { FunnelDots, SortDots } from "./dots";
import type { Kind } from "./lib/labels";
import "./styles/arrange.css";
import "./styles/pixel-button.css";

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
  /** What opens under Filter. */
  filters: ReactNode;
  looking: Looking[];
}

/** The two buttons over a list: what to show, and in which groups and order. */
export function ArrangeTools({ groups, by, onBy, orders, order, onOrder, filters, looking }: Props) {
  const [open, setOpen] = useState<"filter" | "by" | null>(null);

  function choose(then: () => void) {
    then();
    setOpen(null);
  }

  function onLeave(event: FocusEvent<HTMLElement>) {
    if (open === "by" && !event.currentTarget.contains(event.relatedTarget)) setOpen(null);
  }

  return (
    <div className="arrange" onBlur={onLeave} onKeyDown={(event) => event.key === "Escape" && setOpen(null)}>
      <div className="tools">
        <button type="button" className="pixel" aria-expanded={open === "filter"} onClick={() => setOpen(open === "filter" ? null : "filter")}>
          <FunnelDots />
          <span className="caps">Filter</span>
        </button>
        <button
          type="button"
          className="pixel"
          title="Choose the groups and the order"
          aria-expanded={open === "by"}
          onClick={() => setOpen(open === "by" ? null : "by")}
        >
          <SortDots />
          <span className="caps">By {by.name}</span>
        </button>
      </div>
      {open === "filter" && filters}
      {open === "by" && (
        <div className="menu">
          <div role="group" aria-label="Groups">
            {groups.map((it) => (
              <button type="button" key={it.key} aria-pressed={it.key === by.key} onClick={() => choose(() => onBy(it.key))}>
                {it.name}
              </button>
            ))}
          </div>
          <div role="group" aria-label="Order">
            {orders.map((it) => (
              <button type="button" key={it.key} aria-pressed={it.key === order} onClick={() => choose(() => onOrder(it.key))}>
                {it.name}
              </button>
            ))}
          </div>
        </div>
      )}
      {open !== "filter" && looking.length > 0 && (
        <div className="chips">
          {looking.map(({ key, words, kind, letGo }) => (
            <Chip key={key} words={words} kind={kind} on letsGo onClick={letGo} />
          ))}
        </div>
      )}
    </div>
  );
}
