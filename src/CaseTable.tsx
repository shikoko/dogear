import type { Case } from "./caseApi";
import { CaseDots, CaseLabel } from "./CaseState";
import { CaseTick } from "./CaseTick";
import { DownDots, UpDots } from "./dots";
import { keyOf } from "./lib/cases";
import type { CaseList, CaseLook } from "./useCaseList";

interface Props {
  list: CaseList;
  look: CaseLook;
  onLook: (next: Partial<CaseLook>) => void;
  onTick: (it: Case) => void;
  onOpen: (it: Case) => void;
}

const COLUMNS = [
  { key: "title", name: "Test case" },
  { key: "type", name: "Type" },
  { key: "part", name: "Part" },
  { key: "about", name: "Person or place" },
  { key: "version", name: "Last worked in" },
];

/** Every test case in a row of its own, with what tells it apart in columns. A column's name sorts by it. */
export function CaseTable({ list: { groups, by }, look: { order, ticked }, onLook, onTick, onOpen }: Props) {
  return (
    <div className="case-table">
      <header>
        {COLUMNS.map(({ key, name }) => (
          <button
            type="button"
            className={`its-${key}`}
            key={key}
            aria-pressed={order.by === key}
            title={`Sort by ${name.toLowerCase()}`}
            onClick={() => onLook({ order: { by: key, back: order.by === key && !order.back } })}
          >
            <span>{name}</span>
            {order.by === key && (order.back ? <UpDots /> : <DownDots />)}
          </button>
        ))}
      </header>
      {groups.map((group) => (
        <section key={group.key} aria-label={group.name}>
          <h2 className="group">
            {group.state ? <CaseLabel state={group.state} /> : <span className="caps">{group.name}</span>}
            <em>{group.cases.length}</em>
          </h2>
          <ul>
            {group.cases.map((it) => (
              <li key={keyOf(it)}>
                <CaseTick title={it.title} on={ticked.includes(keyOf(it))} onTick={() => onTick(it)} />
                <button type="button" className="its-title" title={it.title} onClick={() => onOpen(it)}>
                  {by.key !== "state" && <CaseDots state={it.state} small />}
                  <span>
                    <b>{it.title}</b>
                    {it.state === "again" && <small>{it.why}</small>}
                  </span>
                </button>
                <span className="its-type">{it.type}</span>
                <span className="its-part">{it.part}</span>
                <span className="its-about">{it.about}</span>
                <span className="its-version">{it.worked ? it.worked.version || "Not known" : it.state === "never" ? "" : "Never"}</span>
              </li>
            ))}
          </ul>
        </section>
      ))}
    </div>
  );
}
