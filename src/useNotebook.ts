import { useCallback, useEffect, useState } from "react";
import * as api from "./api";
import { type Case, cases as readCases } from "./caseApi";
import { type Film, films as readFilms } from "./filmApi";
import { newest } from "./lib/newest";
import { type Plan, plans as readPlans } from "./planApi";
import { type Page, pages as readPages } from "./wikiApi";

/** Everything the notebook shows, read again whenever the app says something changed. */
export function useNotebook() {
  const [now, setNow] = useState<api.Overview | null>(null);
  const [notes, setNotes] = useState<api.Listed[] | null>(null);
  const [plans, setPlans] = useState<Plan[] | null>(null);
  const [films, setFilms] = useState<Film[]>([]);
  const [pages, setPages] = useState<Page[]>([]);
  const [cases, setCases] = useState<Case[]>([]);
  const [fixed, setFixed] = useState<api.Fixed[]>([]);
  const [problem, setProblem] = useState("");
  const [uncounted, setUncounted] = useState("");

  const [asks] = useState(newest);
  const load = useCallback(async () => {
    const isNews = asks();
    // All at once, or a note would be fixed a moment before its step is done.
    let broken = "";
    // The notes matter more than the numbers.
    const counted = api.fixedNotes().catch((reason) => {
      broken = String(reason);
      return [];
    });
    const [now, notes, plans, films, pages, cases, fixed] = await Promise.all([api.overview(), api.notes(), readPlans(), readFilms(), readPages(), readCases(), counted]);
    if (!isNews()) return;
    setNow(now);
    setNotes(notes);
    setPlans(plans);
    setFilms(films);
    setPages(pages);
    setCases(cases);
    setFixed(fixed);
    setUncounted(broken);
  }, [asks]);
  useEffect(() => {
    void load();
    const listening = api.onChanged(() => void load());
    return () => void listening.then((stop) => stop());
  }, [load]);

  /** Does it, and shows how things are after, before it says whether it worked. */
  const change = useCallback(
    async (asked: Promise<void>): Promise<boolean> => {
      let failed = "";
      try {
        await asked;
      } catch (reason) {
        failed = String(reason);
      }
      setProblem(failed);
      await load();
      return !failed;
    },
    [load],
  );

  return { now, notes, plans, films, pages, cases, fixed, problem, uncounted, change };
}

/** All of it, once it's there. */
export type Notebook = { [Name in keyof ReturnType<typeof useNotebook>]: NonNullable<ReturnType<typeof useNotebook>[Name]> };
