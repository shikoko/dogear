import type { Case } from "./caseApi";
import { CaseDots, CaseLabel } from "./CaseState";
import { CaseTick } from "./CaseTick";
import { keyOf } from "./lib/cases";
import type { CaseList, CaseLook } from "./useCaseList";

interface Props {
  list: CaseList;
  look: CaseLook;
  open: string;
  onTick: (it: Case) => void;
  onOpen: (it: Case) => void;
}

/** The test cases in their groups, beside the one that's open. */
export const CaseRows = ({ list: { groups, by }, look: { ticked }, open, onTick, onOpen }: Props) =>
  groups.map((group) => (
    <section key={group.key} aria-label={group.name}>
      <h2 className="group">
        {group.state ? <CaseLabel state={group.state} /> : <span className="caps">{group.name}</span>}
        <em>{group.cases.length}</em>
      </h2>
      {group.cases.map((it) => (
        <div className="case-row" key={keyOf(it)}>
          <CaseTick title={it.title} on={ticked.includes(keyOf(it))} onTick={() => onTick(it)} />
          <button type="button" className="page-row" aria-current={keyOf(it) === open} title={it.title} onClick={() => onOpen(it)}>
            <b>{it.title}</b>
            {by.key !== "state" && <CaseDots state={it.state} small />}
            <small>{[it.type, it.part, it.worked?.version].filter(Boolean).join(", ")}</small>
          </button>
        </div>
      ))}
    </section>
  ));
