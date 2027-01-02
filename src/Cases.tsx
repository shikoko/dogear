import type { Listed, Running } from "./api";
import { CaseArticle } from "./CaseArticle";
import { type Case, startCases } from "./caseApi";
import { CaseTable } from "./CaseTable";
import { CaseTools } from "./CaseTools";
import { BookDots, FilmDots, PlanDots } from "./dots";
import { FindField } from "./FindField";
import { bareOf, keyOf } from "./lib/cases";
import { wordsOf } from "./lib/caseWords";
import { partsOf } from "./lib/labels";
import type { Plan } from "./planApi";
import { type CaseLook, caseList } from "./useCaseList";
import { useScroll } from "./useScroll";
import type { Page } from "./wikiApi";
import "./styles/list-page.css";
import "./styles/page-top.css";
import "./styles/pixel-button.css";
import "./styles/cases.css";

interface Props {
  /** The project's, or everyone's. */
  cases: Case[];
  pages: Page[];
  /** The one that's open. */
  one: Case | undefined;
  onOpen: (it: Case) => void;
  look: CaseLook;
  onLook: (next: Partial<CaseLook>) => void;
  running: Running[];
  change: (asked: Promise<void>) => Promise<boolean>;
  notes: Listed[];
  plans: Plan[];
  onPlan: (plan: Plan) => void;
  /** To the page where Dogear goes through the plan by itself. */
  onRun: (plan: Plan) => void;
  onNote: (note: Listed) => void;
  /** To the pages of the wiki that no test case belongs to. */
  onBare: () => void;
}

/** What's tested again and again, in a table, or the one that's open. */
export function Cases({ cases, pages, one, onOpen, look, onLook, change, onPlan, onRun, onBare, notes, ...its }: Props) {
  const scroll = useScroll("cases");
  const list = caseList(cases, pages, look);
  if (!list) return null;
  const { toTest, ticked } = list;
  // A test plan is about one project.
  const mixed = new Set(list.all.map((it) => it.project)).size > 1;
  const together = new Set(toTest.map((it) => it.project)).size === 1;
  const bare = bareOf(pages, list.all).length;

  async function test(some: Case[], go = onPlan) {
    const [first] = some;
    if (!first) return;
    const made: Plan[] = [];
    await change(startCases(first.project, some.map((it) => it.name)).then((plan) => void made.push(plan)));
    for (const plan of made) {
      onLook({ ticked: [] });
      go(plan);
    }
  }
  const onTick = (it: Case) => onLook({ ticked: look.ticked.includes(keyOf(it)) ? look.ticked.filter((key) => key !== keyOf(it)) : [...look.ticked, keyOf(it)] });
  const count = ticked.length > 0 ? `the ${ticked.length === 1 ? "one" : ticked.length} you ticked` : toTest.length === 1 ? "this one" : `these ${toTest.length}`;
  const buttons = together && (
    <div className="both-ways">
      <button type="button" className="pixel" title="Dogear goes through them in the app by itself, and films each step. You see everything it will do first" onClick={() => void test(toTest, onRun)}>
        <FilmDots /> <span className="caps">Run without you</span>
      </button>
      <button type="button" className="pixel accent" title="Make a test plan of them, for the version you're running" onClick={() => void test(toTest)}>
        <PlanDots small /> <span className="caps">Test {count}</span>
      </button>
    </div>
  );
  const find = <FindField asks="Find a test case" said={look.said} onSay={(said) => onLook({ said })} onEnter={() => list.listed[0] && onOpen(list.listed[0])} />;
  if (one) return <CaseArticle key={keyOf(one)} it={one} words={wordsOf(cases.filter((it) => it.project === one.project), partsOf(notes.filter((it) => it.project === one.project)))} notes={notes} change={change} onPlan={onPlan} onTest={() => void test([one])} {...its} />;
  return (
    <main className="list-page cases-page" ref={scroll}>
      <header className="page-top">
        <h1>Test cases</h1>
        {ticked.length > 0 && (
          <button type="button" className="quiet" onClick={() => onLook({ ticked: [] })}>
            <span className="caps">Untick all</span>
          </button>
        )}
        {buttons}
        {!together && toTest.length > 0 && <small>Choose one project to test them.</small>}
      </header>
      <div className="list-tools">
        {find}
        <CaseTools list={list} look={look} onLook={onLook} />
      </div>
      <CaseTable list={list} mixed={mixed} look={look} onLook={onLook} onTick={onTick} onOpen={onOpen} />
      {list.by.key === "page" && bare > 0 && (
        <button type="button" className="quiet no-cases" onClick={onBare}>
          <BookDots /> <span className="caps">{bare === 1 ? "1 page has no test cases" : `${bare} pages have no test cases`}</span>
        </button>
      )}
    </main>
  );
}
