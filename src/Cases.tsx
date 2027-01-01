import type { Listed, Running } from "./api";
import { CaseArticle } from "./CaseArticle";
import { type Case, startCases } from "./caseApi";
import { CaseRows } from "./CaseRows";
import { CaseTable } from "./CaseTable";
import { CaseTools } from "./CaseTools";
import { PlanDots } from "./dots";
import { FindField } from "./FindField";
import { keyOf } from "./lib/cases";
import type { Plan } from "./planApi";
import { type CaseLook, caseList } from "./useCaseList";
import type { Page } from "./wikiApi";
import "./styles/page-top.css";
import "./styles/pixel-button.css";
import "./styles/wiki-list.css";
import "./styles/cases.css";

interface Props {
  /** The project's, or everyone's. */
  cases: Case[];
  pages: Page[];
  /** The key of the one that's open. */
  open: string;
  onOpen: (key: string) => void;
  look: CaseLook;
  onLook: (next: Partial<CaseLook>) => void;
  running: Running[];
  change: (asked: Promise<void>) => Promise<boolean>;
  notes: Listed[];
  plans: Plan[];
  onPlan: (plan: Plan) => void;
  onNote: (note: Listed) => void;
}

/** What's tested again and again, in a table, or the one that's open. */
export function Cases({ cases, pages, open, onOpen, look, onLook, change, onPlan, ...its }: Props) {
  const list = caseList(cases, pages, look);
  const one = cases.find((it) => keyOf(it) === open);
  if (!list) return null;
  const { toTest, ticked } = list;

  async function test(some: Case[]) {
    const [first] = some;
    if (!first) return;
    const made: Plan[] = [];
    await change(startCases(first.project, some.map((it) => it.name)).then((plan) => void made.push(plan)));
    for (const plan of made) onPlan(plan);
  }
  const onTick = (it: Case) => onLook({ ticked: look.ticked.includes(keyOf(it)) ? look.ticked.filter((key) => key !== keyOf(it)) : [...look.ticked, keyOf(it)] });
  const button = toTest.length > 0 && (
    <button type="button" className="pixel accent" title="Make a test plan of them, for the version you're running" onClick={() => void test(toTest)}>
      <PlanDots small /> <span className="caps">{ticked.length > 0 ? `Test the ${ticked.length} you ticked` : toTest.length === 1 ? "Test this one" : `Test these ${toTest.length}`}</span>
    </button>
  );
  const find = <FindField asks="Find a test case" said={look.said} onSay={(said) => onLook({ said })} onEnter={() => list.listed[0] && onOpen(keyOf(list.listed[0]))} />;
  const beside = document.documentElement.dataset.cases === "A";
  const article = (it: Case, onBack?: () => void) => <CaseArticle key={keyOf(it)} it={it} onPlan={onPlan} onTest={() => void test([it])} onBack={onBack} {...its} />;
  if (beside) {
    return (
      <>
        <nav className="list wiki-list" aria-label="Test cases">
          <div className="find">{find}</div>
          <CaseTools list={list} look={look} onLook={onLook} />
          {button}
          <CaseRows list={list} look={look} open={open} onTick={onTick} onOpen={(it) => onOpen(keyOf(it))} />
        </nav>
        {(one ?? list.listed[0]) && article((one ?? list.listed[0]) as Case)}
      </>
    );
  }
  if (one) return article(one, () => onOpen(""));
  return (
    <main className="cases-page">
      <header className="page-top">
        <h1>Test cases</h1>
        {button}
      </header>
      <div className="find-and-tools">
        {find}
        <CaseTools list={list} look={look} onLook={onLook} />
      </div>
      <CaseTable list={list} look={look} onLook={onLook} onTick={onTick} onOpen={(it) => onOpen(keyOf(it))} />
    </main>
  );
}
