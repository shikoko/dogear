import { useMemo, useState } from "react";
import { Chip } from "./Chip";
import { FindField } from "./FindField";
import { Folded } from "./Folded";
import { byKind, find, type Found, isNews, keyOf, markOf } from "./lib/wiki";
import { useNameOf } from "./useNameOf";
import type { Page } from "./wikiApi";
import "./styles/wiki-list.css";

interface Props {
  pages: Page[];
  /** The key of the one that's open. */
  open: string;
  /** They're from more than one project, so each says which. */
  mixed: boolean;
  onOpen: (page: Page) => void;
  /** The ones without a test case. */
  bare: Page[];
  only: Only | null;
  onOnly: (only: Only | null) => void;
}

/** Only some of the pages: the ones that you haven't seen, the ones that lead nowhere, or the ones without a test case. */
export type Only = "news" | "ends" | "bare";

/** The wiki's pages by their kinds, and what finds one while you type. */
export function WikiList({ pages, open, mixed, onOpen, bare, only, onOnly }: Props) {
  const [said, setSaid] = useState("");

  const inUse = pages.filter((it) => !it.archived);
  const [news, ends] = [inUse.filter(isNews).length, inUse.filter((it) => it.deadEnd).length];
  // The one you're reading stays, though you've seen it now.
  const fits = (it: Page) => (only === "news" ? isNews(it) || keyOf(it) === open : only === "ends" ? it.deadEnd : only !== "bare" || bare.includes(it));
  const shown = inUse.filter(fits);
  const looking = said.trim() !== "";
  const found = useMemo(() => (looking ? find(pages.filter((it) => !it.archived), said) : []), [pages, said, looking]);
  const hits = found.filter((it) => shown.includes(it.page));
  const row = (page: Page, hit?: Found) => <PageRow key={keyOf(page)} page={page} hit={hit} on={keyOf(page) === open} mixed={mixed} onOpen={onOpen} />;

  const chip = (which: Only, words: string, count: number) =>
    (count > 0 || only === which) && <Chip words={words} count={count} on={only === which} onClick={() => onOnly(only === which ? null : which)} />;
  return (
    <nav className="list wiki-list" aria-label="Pages">
      <div className="find">
        <FindField asks="Find a page" said={said} onSay={setSaid} onEnter={() => hits[0] && onOpen(hits[0].page)} />
        {(news > 0 || ends > 0 || bare.length > 0 || only) && (
          <div className="chips">
            {chip("news", "New or changed", news)}
            {chip("ends", "Dead ends", ends)}
            {chip("bare", "No test cases", bare.length)}
          </div>
        )}
        {only === "ends" && <p className="kept">Nothing in these says what they lead to.</p>}
        {only === "bare" && <p className="kept">No test case belongs to these yet.</p>}
      </div>
      {looking && hits.map((hit) => row(hit.page, hit))}
      {looking && hits.length === 0 && <p className="kept">No page has that.</p>}
      {!looking &&
        byKind(shown).map((kind) => (
          <section key={kind.name} aria-label={kind.name}>
            <h2 className="group">
              <span className="caps">{kind.name}</span>
              <em>{kind.pages.length}</em>
            </h2>
            {kind.pages.map((page) => row(page))}
          </section>
        ))}
      {!looking && !only && (
        <section className="archive">
          <Folded name="Taken out">{pages.filter((it) => it.archived).map((page) => row(page))}</Folded>
        </section>
      )}
    </nav>
  );
}

interface RowProps {
  page: Page;
  hit?: Found | undefined;
  on: boolean;
  mixed: boolean;
  onOpen: (page: Page) => void;
}

/** A page in a list, with where the words are that you're looking for. */
export function PageRow({ page, hit, on, mixed, onOpen }: RowProps) {
  const nameOf = useNameOf();
  const mark = markOf(page);
  const under = [mixed && nameOf(page.project), hit && page.kind].filter(Boolean).join(", ");
  return (
    <button type="button" className="page-row" aria-current={on} title={page.title} onClick={() => onOpen(page)}>
      <b>{page.title}</b>
      {mark && <span className="to-see">{mark}</span>}
      {under && <small>{under}</small>}
      {hit?.around && (
        <small className="around">
          {hit.around.before}
          <mark>{hit.around.words}</mark>
          {hit.around.after}
        </small>
      )}
    </button>
  );
}
