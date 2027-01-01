import type { Listed, Running } from "./api";
import type { Case } from "./caseApi";
import { CaseHistory } from "./CaseHistory";
import { CaseLabel } from "./CaseState";
import { Label } from "./Chip";
import { BackDots, PlanDots, StepDots } from "./dots";
import { plain } from "./lib/labels";
import { PageChip } from "./PageChip";
import { PageSteps } from "./PageSteps";
import type { Plan } from "./planApi";
import { useWiki } from "./useWiki";
import { Words } from "./Words";
import "./styles/open-note.css";
import "./styles/wiki-page.css";

interface Props {
  it: Case;
  running: Running[];
  notes: Listed[];
  plans: Plan[];
  onPlan: (plan: Plan) => void;
  onNote: (note: Listed) => void;
  onTest: () => void;
  onBack?: (() => void) | undefined;
}

/** A test case: what to do and what to see, where it stands, and every time it was tested. */
export function CaseArticle({ it, running, notes, plans, onPlan, onNote, onTest, onBack }: Props) {
  const { pages } = useWiki();
  const onPage = pages.some((page) => page.project === it.project && it.pages.includes(page.name) && plain(page.title) === plain(it.about));
  return (
    <main className="open wiki-page case-page">
      <div className="page-and-beside">
        <div className="page-beside">
          <CaseHistory it={it} plans={plans} notes={notes} onPlan={onPlan} onNote={onNote} />
        </div>
        <div className="body">
          {onBack && (
            <button type="button" className="quiet go-back" onClick={onBack}>
              <BackDots /> <span className="caps">All test cases</span>
            </button>
          )}
          <div className="where">
            <CaseLabel state={it.state} />
          </div>
          <h1 className={it.title.length > 90 ? "long" : undefined}>{it.title}</h1>
          <div className="labels">
            {/* A page says it, too. */}
            {[it.type, it.part, onPage ? "" : it.about].filter(Boolean).map((words) => (
              <Label key={words} words={words} />
            ))}
            {it.pages.map((name) => (
              <PageChip key={name} project={it.project} name={name} />
            ))}
          </div>
          {it.state === "again" && (
            <div className="what-changed">
              <StepDots kind="again" small />
              <div>
                <h2>Test it again</h2>
                <p>{it.why}</p>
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
            <button type="button" className="pixel accent test-this" title="Make a test plan of this, for the version you're running" onClick={onTest}>
              <PlanDots small /> <span className="caps">Test this</span>
            </button>
            <PageSteps project={it.project} parts={[{ name: "", about: "", steps: it.steps }]} running={running} />
          </section>
        </div>
      </div>
    </main>
  );
}
