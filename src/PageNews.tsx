import { useEffect, useRef, useState } from "react";
import { StepDots } from "./dots";
import { type Change, openPage, type Page } from "./wikiApi";

export interface News {
  isNew: boolean;
  /** Every change since you opened it last. */
  changes: Change[];
}

/** What's new about it, for as long as it's open. Dogear only knows that you opened it. */
export function useNews(page: Page, change: (asked: Promise<void>) => Promise<boolean>): News {
  const [isNew] = useState(page.isNew);
  const [changes, setChanges] = useState(page.news);
  const unseen = page.isNew || page.news.length > 0;
  // It can change while you read it.
  const more = page.news.filter((it) => !changes.some((known) => known.at === it.at));
  if (more.length > 0) setChanges([...changes, ...more]);
  const see = useRef(() => {});
  useEffect(() => {
    see.current = () => void change(openPage(page));
  });
  useEffect(() => {
    if (unseen && !page.unreadable) see.current();
  }, [unseen, page.unreadable]);
  return { isNew, changes };
}

/** Every change since you opened it last, or else the last one, quietly. */
export function WhatChanged({ news, last }: { news: Change[]; last: string }) {
  if (news.length === 0) return last ? <p className="last-change">Last change: {last}</p> : null;
  return (
    <div className="what-changed">
      <StepDots kind="again" small />
      <div>
        <h2>Changed since you were here</h2>
        {news.map((it) => (
          <p key={it.at}>{it.words}</p>
        ))}
      </div>
    </div>
  );
}
