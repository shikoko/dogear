import { useCallback, useEffect } from "react";
import type { Listed, Running } from "./api";
import type { Case } from "./caseApi";
import { bareOf, casesOf } from "./lib/cases";
import { keyOf } from "./lib/wiki";
import type { Plan } from "./planApi";
import { type Page, pageInNotebook } from "./wikiApi";
import { WikiArticle } from "./WikiArticle";
import { WikiFront } from "./WikiFront";
import { type Only, WikiList } from "./WikiList";

interface Props {
  /** The project's, or everyone's. */
  pages: Page[];
  /** The key of the page that's open. */
  open: string;
  mixed: boolean;
  running: Running[];
  change: (asked: Promise<void>) => Promise<boolean>;
  onOpen: (key: string) => void;
  notes: Listed[];
  plans: Plan[];
  onNote: (note: Listed) => void;
  onPlan: (plan: Plan) => void;
  cases: Case[];
  onCase: (it: Case) => void;
  /** Which of the pages the list has. */
  only: Only | null;
  onOnly: (only: Only | null) => void;
}

/** The pages about how an app works, beside the one that's open. */
export function Wiki({ pages, open, mixed, running, change, onOpen, cases, only, onOnly, ...its }: Props) {
  const page = pages.find((it) => keyOf(it) === open);
  const project = page?.project ?? "";
  const onPage = useCallback((name: string) => onOpen(keyOf({ project, name })), [onOpen, project]);
  const name = page && !page.archived ? page.name : "";
  useEffect(() => {
    if (!name) return;
    // A note that you make over the app now belongs to it.
    void pageInNotebook({ project, name });
    return () => void pageInNotebook(null);
  }, [project, name]);
  return (
    <>
      <WikiList pages={pages} bare={bareOf(pages, cases)} only={only} onOnly={onOnly} open={open} mixed={mixed && new Set(pages.map((it) => it.project)).size > 1} onOpen={(it) => onOpen(keyOf(it))} />
      {page ? (
        <WikiArticle key={open} page={page} pages={pages.filter((it) => it.project === project)} cases={cases.some((it) => it.project === project && !it.archived) ? casesOf(page, cases) : null} running={running} change={change} onPage={onPage} {...its} />
      ) : (
        <WikiFront pages={pages} onOpen={(it) => onOpen(keyOf(it))} />
      )}
    </>
  );
}
