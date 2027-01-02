import { useEffect } from "react";
import type { Listed, Running } from "./api";
import type { Case } from "./caseApi";
import { Crumb } from "./Crumb";
import { casesOf } from "./lib/cases";
import type { Plan } from "./planApi";
import { type Page, pageInNotebook } from "./wikiApi";
import { WikiArticle } from "./WikiArticle";

interface Props {
  page: Page;
  /** Everyone's, as all the rest. */
  pages: Page[];
  running: Running[];
  change: (asked: Promise<void>) => Promise<boolean>;
  onOpen: (page: Page) => void;
  notes: Listed[];
  plans: Plan[];
  onNote: (note: Listed) => void;
  onPlan: (plan: Plan) => void;
  cases: Case[];
  onCase: (it: Case) => void;
}

/** A page of the wiki that's open. */
export function Wiki({ page, pages, onOpen, cases, ...its }: Props) {
  const { project } = page;
  const name = page.archived ? "" : page.name;
  useEffect(() => {
    if (!name) return;
    // A note that you make over the app now belongs to it.
    void pageInNotebook({ project, name });
    return () => void pageInNotebook(null);
  }, [project, name]);
  const beside = pages.filter((it) => it.project === project);
  const hasCases = cases.some((it) => it.project === project && !it.archived);
  return (
    <>
      <Crumb />
      <WikiArticle page={page} pages={beside} cases={hasCases ? casesOf(page, cases) : null} onPage={(name) => {
          const to = beside.find((it) => it.name === name);
          if (to) onOpen(to);
        }} {...its} />
    </>
  );
}
