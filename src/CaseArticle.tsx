import { useState } from "react";
import type { Listed, Running } from "./api";
import { type Case, deleteCase, putCaseBack, testCaseAgain } from "./caseApi";
import { CaseHistory } from "./CaseHistory";
import { CaseLabels } from "./CaseLabels";
import { CaseLabel } from "./CaseState";
import { CopyForClaude } from "./CopyForClaude";
import { Crumb } from "./Crumb";
import { PlanDots, StepDots } from "./dots";
import { BinIcon } from "./icons";
import { aboutCase, aboutCaseStep } from "./lib/asking";
import type { CaseWords } from "./lib/caseWords";
import { More } from "./More";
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
}

/** A test case: what to do and what to see, where it stands, and every time it was tested. */
export function CaseArticle({ it, words, running, notes, plans, change, onPlan, onNote, onTest }: Props) {
  if (it.unreadable) {
    return (
      <>
        <Crumb />
        <main className="open case-page">
          <div className="body">
            <h1>This test case can&apos;t be read</h1>
            <p role="alert">{it.unreadable}</p>
          </div>
        </main>
      </>
    );
  }
  return (
    <>
      <Crumb>
        <More>
          <button type="button" title="With its history" onClick={() => void change(deleteCase(it))}>
            <BinIcon /> Move to the Recycle Bin
          </button>
        </More>
      </Crumb>
      <main className="open wiki-page case-page">
        <div className="page-and-beside">
          <div className="page-beside">
            <CaseHistory it={it} plans={plans} notes={notes} onPlan={onPlan} onNote={onNote} />
          </div>
          <div className="body">
            <div className="where">
              <CaseLabel state={it.state} />
              <CopyForClaude text={aboutCase(it)} what="test case" change={change} />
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
              <PageSteps project={it.project} parts={[{ name: "", about: "", steps: it.steps }]} running={running} forClaude={(step, number) => aboutCaseStep(it, step, number)} />
            </section>
            <Actions it={it} change={change} />
          </div>
        </div>
      </main>
    </>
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
  const canMark = !it.archived && !it.why && it.state !== "never";
  if (!it.archived && !canMark) return null;
  return (
    <div className="actions">
      {it.archived && <span>Claude took this test case out.</span>}
      {it.archived && (
        <button type="button" className="pixel" onClick={() => void change(putCaseBack(it))}>
          <span className="caps">Put it back</span>
        </button>
      )}
      {canMark && (
        <button type="button" className="pixel" title="Say why it has to be tested again" onClick={() => setAsking(true)}>
          <StepDots kind="again" /> <span className="caps">Mark to test again</span>
        </button>
      )}
    </div>
  );
}
