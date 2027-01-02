import { type ReactNode, useMemo, useState } from "react";
import { Chip } from "./Chip";
import { BookDots } from "./dots";
import { FindField } from "./FindField";
import { Folded } from "./Folded";
import { byKind, find, isNews, keyOf, markOf } from "./lib/wiki";
import { PageRow } from "./PageRow";
import { pictureOf } from "./lib/wikiPictures";
import { useNameOf } from "./useNameOf";
import { useScroll } from "./useScroll";
import type { Page } from "./wikiApi";
import "./styles/list-page.css";
import "./styles/page-cards.css";
import "./styles/page-top.css";
import "./styles/wiki-list.css";

interface Props {
  pages: Page[];
  /** They're from more than one project, so each says which. */
  mixed: boolean;
  onOpen: (page: Page) => void;
  /** The ones without a test case. */
  bare: Page[];
  look: WikiLook;
  onLook: (look: WikiLook) => void;
}

/** Only some of the pages: the ones that lead nowhere, or the ones without a test case. */
export type Only = "ends" | "bare";

/** What's kept while you read a page, and go back. */
export interface WikiLook {
  only: Only | null;
  said: string;
}

/** This many cards at first, as an AI can write a whole wiki at once. All of them are in the list under them too. */
const ROOM = 8;

/** The wiki: what's new or changed, then every page by its kind, and what finds one while you type. */
export function WikiPage({ pages, mixed, onOpen, bare, look: { only, said }, onLook }: Props) {
  const scroll = useScroll("wiki");
  const inUse = useMemo(() => pages.filter((it) => !it.archived), [pages]);
  const ends = inUse.filter((it) => it.deadEnd).length;
  const shown = inUse.filter((it) => (only === "ends" ? it.deadEnd : only !== "bare" || bare.includes(it)));
  const looking = said.trim() !== "";
  const found = useMemo(() => (looking ? find(inUse, said) : []), [inUse, said, looking]);
  const hits = found.filter((it) => shown.includes(it.page));
  const news = looking || only ? [] : inUse.filter(isNews);
  const [all, setAll] = useState(false);

  const chip = (which: Only, words: string, count: number) =>
    (count > 0 || only === which) && <Chip words={words} count={count} on={only === which} onClick={() => onLook({ said, only: only === which ? null : which })} />;
  const row = (page: Page) => <PageRow key={keyOf(page)} page={page} mixed={mixed} onOpen={onOpen} />;
  const index = (all: Page[]): ReactNode => <div className="index">{all.map(row)}</div>;
  return (
    <main className="list-page wiki-places" ref={scroll}>
      <header className="page-top">
        <h1>Wiki</h1>
        <FindField asks="Find a page" said={said} onSay={(said) => onLook({ only, said })} onEnter={() => hits[0] && onOpen(hits[0].page)} />
      </header>
      {(ends > 0 || bare.length > 0 || only) && (
        <div className="chips">
          {chip("ends", "Dead ends", ends)}
          {chip("bare", "No test cases", bare.length)}
        </div>
      )}
      {only === "ends" && <p className="kept">Nothing in these says what they lead to.</p>}
      {only === "bare" && <p className="kept">No test case belongs to these yet.</p>}
      {news.length > 0 && (
        <section aria-label="New or changed">
          <h2>New or changed</h2>
          <div className="page-cards">
            {news.slice(0, all ? news.length : ROOM).map((page) => (
              <PageCard key={keyOf(page)} page={page} mixed={mixed} onOpen={() => onOpen(page)} />
            ))}
          </div>
          {!all && news.length > ROOM && (
            <button type="button" className="quiet" onClick={() => setAll(true)}>
              {news.length - ROOM} more
            </button>
          )}
        </section>
      )}
      {looking && hits.map((hit) => <PageRow key={keyOf(hit.page)} page={hit.page} hit={hit} mixed={mixed} onOpen={onOpen} />)}
      {looking && hits.length === 0 && <p className="kept">No page has that.</p>}
      {!looking &&
        byKind(shown).map((kind) => (
          <section key={kind.name} aria-label={kind.name}>
            <h2>{kind.name}</h2>
            {index(kind.pages)}
          </section>
        ))}
      {!looking && !only && (
        <div className="archive">
          <Folded name="Taken out">{pages.filter((it) => it.archived).map(row)}</Folded>
        </div>
      )}
    </main>
  );
}

/** One that you haven't read as it is now, with what's different. */
function PageCard({ page, mixed, onOpen }: { page: Page; mixed: boolean; onOpen: () => void }) {
  const nameOf = useNameOf();
  return (
    <button type="button" className="card" onClick={onOpen}>
      <PagePicture page={page} />
      <span className="words">
        <small>
          <span className="to-see">{markOf(page)}</span> {[page.kind, mixed && nameOf(page.project)].filter(Boolean).join(", ")}
        </small>
        <strong>{page.title}</strong>
        <span className="what-is-new">{page.news.map((it) => it.words).join(" · ") || page.about}</span>
      </span>
    </button>
  );
}

/** The page's first picture, or an open book. */
function PagePicture({ page }: { page: Page }) {
  const [failed, setFailed] = useState(false);
  const file = page.pictures[0]?.file;
  return (
    <span className="page-picture">
      {file && !failed ? <img src={pictureOf(page, file)} alt="" loading="lazy" decoding="async" onError={() => setFailed(true)} /> : <BookDots />}
    </span>
  );
}
