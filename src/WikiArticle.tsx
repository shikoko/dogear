import { useRef } from "react";
import type { Listed } from "./api";
import type { Case } from "./caseApi";
import { CaseDots } from "./CaseState";
import { BookDots } from "./dots";
import { BinIcon } from "./icons";
import { PageCases } from "./PageCases";
import { PageLinks } from "./PageLink";
import { WhatChanged } from "./PageNews";
import { PageNotes } from "./PageNotes";
import { PagePictures } from "./PagePictures";
import { PagePlans, TestThis } from "./PagePlans";
import { PageSteps } from "./PageSteps";
import type { Plan } from "./planApi";
import { GoToPlace, QuickActions } from "./QuickActions";
import { useKeys } from "./useKeys";
import { Linked } from "./useLinking";
import { type PageProps, usePage } from "./usePage";
import { deletePage, putPageBack } from "./wikiApi";
import { WikiText } from "./WikiText";
import "./styles/open-note.css";
import "./styles/wiki-page.css";

interface Props extends PageProps {
  /** Everyone's, as the plans. */
  notes: Listed[];
  plans: Plan[];
  onNote: (note: Listed) => void;
  onPlan: (plan: Plan) => void;
  /** The ones that belong to it, or null if the project has none at all. */
  cases: Case[] | null;
  onCase: (it: Case) => void;
}

/** A page of the wiki: how something in the app works, with the buttons to try it. */
export function WikiArticle({ notes, plans, onNote, onPlan, cases, onCase, ...its }: Props) {
  const { page, running, change } = its;
  const { news, buttons, linking, old, from, keys } = usePage(its, false);
  useKeys(keys);
  const testCases = useRef<HTMLElement>(null);
  const [first] = cases ?? [];

  if (page.unreadable) {
    return (
      <main className="open">
        <div className="body">
          <h1>This page can&apos;t be read</h1>
          <p role="alert">{page.unreadable}</p>
        </div>
      </main>
    );
  }
  return (
    <Linked value={linking}>
      <main className="open wiki-page">
        <div className="page-and-beside">
          <div className="page-beside">
            <PagePictures key={page.at} page={page} />
            {!page.archived && <QuickActions page={page} buttons={buttons} />}
          </div>
          <div className="body">
            <div className="where">
              {news.isNew && <span className="status is-news">New</span>}
              <span className="status">
                <BookDots small /> <span className="caps">{page.kind}</span>
              </span>
              {page.version && <small>{page.version}</small>}
              {cases && first && (
                <button type="button" className="chip its-cases" title="Go to the test cases" onClick={() => testCases.current?.scrollIntoView({ block: "start", behavior: "smooth" })}>
                  <CaseDots state={first.state} small />
                  <span>{cases.length === 1 ? "1 test case" : `${cases.length} test cases`}</span>
                </button>
              )}
            </div>
            <h1 className={page.title.length > 90 ? "long" : undefined}>{page.title}</h1>
            <WhatChanged news={news.changes} last={page.changed} />
            {old && <p className="update-first">{old}</p>}
            {(page.where || buttons.goes) && (
              <div className="its-place">
                {page.where && <span>{page.where}</span>}
                <GoToPlace page={page} buttons={buttons} />
              </div>
            )}
            {page.about && <WikiText text={page.about} />}
            {page.sections
              // The buttons are beside it all, where they stay in sight.
              .filter((section) => section.what !== "actions" || section.text)
              .map((section, index) => (
                <section key={index}>
                  {section.name && <h2>{section.name}</h2>}
                  {section.what === "steps" && section.steps.length > 0 && <TestThis page={page} change={change} onPlan={onPlan} />}
                  {section.steps.length > 0 ? <PageSteps project={page.project} parts={section.steps} running={running} /> : <WikiText text={section.text} />}
                </section>
              ))}
            {cases && !page.archived && <PageCases cases={cases} change={change} onPlan={onPlan} onCase={onCase} at={testCases} />}
            {from.length > 0 && (
              <section>
                <h2>Pages that link here</h2>
                <PageLinks pages={from} />
              </section>
            )}
            <PageNotes page={page} notes={notes} change={change} onNote={onNote} />
            <PagePlans page={page} plans={plans} notes={notes} onPlan={onPlan} />
            {page.archived && <InArchive page={page} change={change} />}
          </div>
        </div>
      </main>
    </Linked>
  );
}

function InArchive({ page, change }: Pick<Props, "page" | "change">) {
  return (
    <div className="actions">
      <span>Claude took this page out of the wiki.</span>
      <button type="button" className="pixel" onClick={() => void change(putPageBack(page))}>
        <span className="caps">Put it back</span>
      </button>
      <span className="tail">
        <button type="button" title="Move to the Recycle Bin" aria-label="Move to the Recycle Bin" onClick={() => void change(deletePage(page))}>
          <BinIcon />
        </button>
      </span>
    </div>
  );
}
