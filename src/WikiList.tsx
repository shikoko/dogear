import { type KeyboardEvent, useMemo, useRef, useState } from "react";
import { Chip } from "./Chip";
import { FindDots } from "./dots";
import { Folded } from "./Folded";
import { byKind, find, type Found, isNews, keyOf, markOf } from "./lib/wiki";
import { useKeys } from "./useKeys";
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
}

/** Only some of the pages: the ones that you haven't seen, or the ones that lead nowhere. */
type Only = "news" | "ends";

/** The wiki's pages by their kinds, and what finds one while you type. */
export function WikiList({ pages, open, mixed, onOpen }: Props) {
  const [said, setSaid] = useState("");
  const [only, setOnly] = useState<Only | null>(null);
  const box = useRef<HTMLInputElement>(null);
  function look() {
    box.current?.focus();
    box.current?.select();
  }
  useKeys({ "ctrl+f": look, "/": look });

  const inUse = pages.filter((it) => !it.archived);
  const [news, ends] = [inUse.filter(isNews).length, inUse.filter((it) => it.deadEnd).length];
  // The one you're reading stays, though you've seen it now.
  const shown = inUse.filter((it) => (only === "news" ? isNews(it) || keyOf(it) === open : only !== "ends" || it.deadEnd));
  const looking = said.trim() !== "";
  const found = useMemo(() => (looking ? find(pages.filter((it) => !it.archived), said) : []), [pages, said, looking]);
  const hits = found.filter((it) => shown.includes(it.page));
  const row = (page: Page, hit?: Found) => <PageRow key={keyOf(page)} page={page} hit={hit} on={keyOf(page) === open} mixed={mixed} onOpen={onOpen} />;

  function onKey(event: KeyboardEvent) {
    const [first] = hits;
    if (event.key === "Enter" && !event.nativeEvent.isComposing && first) onOpen(first.page);
    if (event.key === "Escape") setSaid("");
  }
  const chip = (which: Only, words: string, count: number) =>
    (count > 0 || only === which) && <Chip words={words} count={count} on={only === which} onClick={() => setOnly(only === which ? null : which)} />;
  return (
    <nav className="list wiki-list" aria-label="Pages">
      <div className="find">
        <label>
          <FindDots />
          <input ref={box} type="text" value={said} placeholder="Find a page" aria-label="Find a page" spellCheck={false} onChange={(event) => setSaid(event.target.value)} onKeyDown={onKey} />
        </label>
        {(news > 0 || ends > 0 || only) && (
          <div className="chips">
            {chip("news", "New or changed", news)}
            {chip("ends", "Dead ends", ends)}
          </div>
        )}
        {only === "ends" && <p className="kept">Nothing in these says what they lead to.</p>}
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
