import { useMemo } from "react";
import type { Running } from "./api";
import { runningFor } from "./lib/version";
import { linksTo } from "./lib/wiki";
import { useNews } from "./PageNews";
import { PLACE, useActions } from "./useActions";
import type { Keys } from "./useKeys";
import { openPage, type Page } from "./wikiApi";

export interface PageProps {
  page: Page;
  /** Every page of its project. */
  pages: Page[];
  running: Running[];
  change: (asked: Promise<void>) => Promise<boolean>;
  onPage: (name: string) => void;
}

/** What a page shows and does in the notebook and in the small box. `stays` is for the box, which stays open. */
export function usePage({ page, pages, running, change, onPage }: PageProps, stays: boolean) {
  const news = useNews(page, () => void change(openPage(page)));
  const buttons = useActions(page, stays);
  const titles = useMemo(() => new Map(pages.filter((it) => !it.archived).map((it) => [it.name, it.title])), [pages]);
  const linking = useMemo(() => ({ titles, onPage }), [titles, onPage]);
  const { older, versions } = runningFor(page.project, page.version, running);
  const press = Object.fromEntries(buttons.all.map((_, index) => [String(index + 1), () => buttons.press(index + 1)]));
  const no = () => buttons.answer(false);
  /** Its numbers, and T for its place. While a button asks whether you're sure, there's only the answer to that. */
  const keys: Keys = buttons.asking ? { y: () => buttons.answer(true), n: no, escape: no } : { ...press, ...(buttons.goes && { t: () => buttons.press(PLACE) }) };
  const old = older ? `You're running ${versions}, and this page is about ${page.version}. Its buttons may not work there yet.` : "";
  return { news, buttons, linking, old, from: linksTo(page, pages), keys };
}
