import { useState } from "react";
import type { Listed, Running } from "./api";
import { type Case, deleteCase, putCaseBack, testCaseAgain } from "./caseApi";
import { CaseHistory } from "./CaseHistory";
import { CaseLabels } from "./CaseLabels";
import { CaseLabel } from "./CaseState";
import { BackDots, PlanDots, StepDots } from "./dots";
import { BinIcon } from "./icons";
import type { CaseWords } from "./lib/caseWords";
import { PageSteps } from "./PageSteps";
import type { Plan } from "./planApi";
import { Words } from "./Words";
import { WordsBox } from "./WordsBox";
import "./styles/open-note.css";
import "./styles/wiki-page.css";

interface Props {
  it: Case;
  words: CaseWords;
  running: Running[];
  notes: Listed[];
  plans: Plan[];
  change: (asked: Promise<void>) => Promise<boolean>;
  onPlan: (plan: Plan) => void;
  onNote: (note: Listed) => void;
  onTest: () => void;
  onBack: () => void;
}

/** A test case: what to do and what to see, where it stands, and every time it was tested. */
export function CaseArticle({ it, words, running, notes, plans, change, onPlan, onNote, onTest, onBack }: Props) {
  const back = (
    <button type="button" className="quiet go-back" onClick={onBack}>
      <BackDots /> <span className="caps">All test cases</span>
    </button>
  );
  if (it.unreadable) {
    return (
      <main className="open case-page">
        <div className="body">
          {back}
          <h1>This test case can&apos;t be read</h1>
          <p role="alert">{it.unreadable}</p>
        </div>
      </main>
    );
  }
  return (
    <main className="open wiki-page case-page">
      <div className="page-and-beside">
        <div className="page-beside">
          <CaseHistory it={it} plans={plans} notes={notes} onPlan={onPlan} onNote={onNote} />
        </div>
        <div className="body">
          {back}
          <div className="where">
            <CaseLabel state={it.state} />
          </div>
          <h1 className={it.title.length > 90 ? "long" : undefined}>{it.title}</h1>
          <CaseLabels it={it} words={words} change={change} />
          {it.why && (
            <div className="what-changed">
              <StepDots kind="again" small />
              <div>
                <h2>Test it again</h2>
                <p>
                  <Words text={it.why} />
                </p>
                {it.marked && (
                  <button type="button" className="quiet" onClick={() => void change(testCaseAgain(it, ""))}>
                    <span className="caps">It doesn&apos;t need it</span>
                  </button>
                )}
              </div>
            </div>
          )}
          {it.text && (
            <p className="its-text">
              <Words text={it.text} />
            </p>
          )}
          <section>
            <h2>Steps</h2>
            {!it.archived && (
              <button type="button" className="pixel accent test-this" title="Make a test plan of this, for the version you're running" onClick={onTest}>
                <PlanDots small /> <span className="caps">Test this</span>
              </button>
            )}
            <PageSteps project={it.project} parts={[{ name: "", about: "", steps: it.steps }]} running={running} />
          </section>
          <Actions it={it} change={change} />
        </div>
      </div>
    </main>
  );
}

/** What else you can do with it. */
function Actions({ it, change }: Pick<Props, "it" | "change">) {
  const [asking, setAsking] = useState(false);
  if (asking) {
    return (
      <WordsBox
        asks="Why does it have to be tested again?"
        onSend={async (why) => {
          if (await change(testCaseAgain(it, why))) setAsking(false);
        }}
        onCancel={() => setAsking(false)}
      >
        <span className="caps">Save</span>
      </WordsBox>
    );
  }
  return (
    <div className="actions">
      {it.archived && <span>Claude took this test case out.</span>}
      {it.archived && (
        <button type="button" className="pixel" onClick={() => void change(putCaseBack(it))}>
          <span className="caps">Put it back</span>
        </button>
      )}
      {!it.archived && !it.why && it.state !== "never" && (
        <button type="button" className="pixel" title="Say why it has to be tested again" onClick={() => setAsking(true)}>
          <StepDots kind="again" /> <span className="caps">Mark to test again</span>
        </button>
      )}
      <span className="tail">
        <button type="button" title="Move it to the Recycle Bin, with its history" aria-label="Move to the Recycle Bin" onClick={() => void change(deleteCase(it))}>
          <BinIcon />
        </button>
      </span>
    </div>
  );
}
