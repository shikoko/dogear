import { useState } from "react";
import type { Listed } from "../api";
import type { Case } from "../caseApi";
import { CaseHistory } from "../CaseHistory";
import { CaseLabel } from "../CaseState";
import { CaseTable } from "../CaseTable";
import { Crumb } from "../Crumb";
import { StepDots } from "../dots";
import { FindField } from "../FindField";
import { Label } from "../Chip";
import { PageChip } from "../PageChip";
import { PageSteps } from "../PageSteps";
import type { Plan } from "../planApi";
import { caseList, type CaseLook } from "../useCaseList";
import { useScroll } from "../useScroll";
import type { Page } from "../wikiApi";
import { Words } from "../Words";
import { toRead } from "./reads";
import { Top } from "./Top";
import "../styles/arrange.css";
import "../styles/cases.css";
import "../styles/list-page.css";
import "../styles/open-note.css";
import "../styles/wiki-page.css";
import "./styles/reading.css";

/** What you look for, when you come back from one. By where they stand, the ones to test again first. */
let kept: CaseLook = { by: "state", order: { by: "title", back: false }, wanted: {}, said: "", ticked: [] };

interface ListProps {
  cases: Case[];
  pages: Page[];
  onCase: (it: Case) => void;
}

export function CasesOnPhone({ cases, pages, onCase }: ListProps) {
  const scroll = useScroll("phone cases");
  const [look, setLook] = useState(kept);
  const onLook = (next: Partial<CaseLook>) => setLook((kept = { ...look, ...next }));
  const list = caseList(cases, pages, look);
  return (
    <main className="list-page cases-page" ref={scroll}>
      <Top title="Test cases" />
      {cases.length > 0 && list ? (
        <>
          <FindField asks="Find a test case" said={look.said} onSay={(said) => onLook({ said })} onEnter={() => list.listed[0] && onCase(list.listed[0])} />
          <CaseTable list={list} mixed={false} look={look} onLook={onLook} onOpen={onCase} />
        </>
      ) : (
        <p className="kept">This project has no test cases yet. Claude can write them.</p>
      )}
    </main>
  );
}

interface Props {
  it: Case;
  plans: Plan[];
  notes: Listed[];
  onPlan: (plan: Plan) => void;
  onNote: (note: Listed) => void;
}

/** A test case to read: where it stands, every time it was tested, and its steps. */
export const CaseOnPhone = ({ it, plans, notes, onPlan, onNote }: Props) => (
  <>
    <Crumb />
    <main className="open wiki-page case-page">
      <div className="body">
        <div className="where">
          <CaseLabel state={it.state} />
        </div>
        <h1 className={it.title.length > 90 ? "long" : undefined}>{it.title}</h1>
        {it.unreadable && <p role="alert">{it.unreadable}</p>}
        <div className="labels">
          {[it.type, it.part, it.about].map((words) => words && <Label key={words} words={words} />)}
          {it.pages.map((name) => (
            <PageChip key={name} project={it.project} name={name} />
          ))}
        </div>
        {it.why && (
          <div className="what-changed">
            <StepDots kind="again" small />
            <div>
              <h2>Test it again</h2>
              <p>
                <Words text={it.why} />
              </p>
            </div>
          </div>
        )}
        {it.text && (
          <p className="its-text">
            <Words text={it.text} />
          </p>
        )}
        <CaseHistory it={it} plans={plans} notes={notes} onPlan={onPlan} onNote={onNote} />
        {it.steps.length > 0 && (
          <section>
            <h2>Steps</h2>
            <PageSteps project={it.project} parts={toRead([{ name: "", about: "", steps: it.steps }])} running={[]} />
          </section>
        )}
      </div>
    </main>
  </>
);
