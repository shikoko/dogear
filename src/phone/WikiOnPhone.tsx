import { useMemo, useState } from "react";
import type { Listed } from "../api";
import type { Case } from "../caseApi";
import { CaseDots } from "../CaseState";
import { Crumb } from "../Crumb";
import { BookDots } from "../dots";
import { FindField } from "../FindField";
import { casesOf } from "../lib/cases";
import { byKind, find, isNews, keyOf, linksTo, markOf, notesOf } from "../lib/wiki";
import { NoteRow } from "../NoteRow";
import { LinksToPages } from "../PageChip";
import { PageLinks } from "../PageLink";
import { useNews, WhatChanged } from "../PageNews";
import { PageRow } from "../PageRow";
import { PageSteps } from "../PageSteps";
import { useScroll } from "../useScroll";
import type { Page } from "../wikiApi";
import { WikiText } from "../WikiText";
import { toRead } from "./reads";
import { Top } from "./Top";
import "../styles/list-page.css";
import "../styles/open-note.css";
import "../styles/wiki-list.css";
import "../styles/wiki-page.css";
import "./styles/reading.css";

/** This many at first, as an AI can write a whole wiki at once. All of them are in the list under them too. */
const ROOM = 8;
/** What you look for, and how many of the new ones show, when you come back from a page. */
const kept = { said: "", all: false };

/** The wiki: what's new or changed, then every page by its kind, and what finds one while you type. */
export function WikiOnPhone({ pages, onPage }: { pages: Page[]; onPage: (page: Page) => void }) {
  const scroll = useScroll("phone wiki");
  const [said, setSaid] = useState(kept.said);
  const [all, setAll] = useState(kept.all);
  const isLooking = said.trim() !== "";
  const hits = useMemo(() => (isLooking ? find(pages, said) : []), [pages, said, isLooking]);
  const news = pages.filter(isNews);
  return (
    <main className="list-page wiki-places" ref={scroll}>
      <Top title="Wiki" />
      {pages.length > 0 ? (
        <FindField asks="Find a page" said={said} onSay={(next) => setSaid((kept.said = next))} onEnter={() => hits[0] && onPage(hits[0].page)} />
      ) : (
        <p className="kept">This project has no wiki yet. Claude can write one.</p>
      )}
      {isLooking && (
        <div className="rows">
          {hits.map((hit) => (
            <PageRow key={keyOf(hit.page)} page={hit.page} hit={hit} mixed={false} onOpen={onPage} />
          ))}
          {hits.length === 0 && <p className="kept">No page has that.</p>}
        </div>
      )}
      {!isLooking && news.length > 0 && (
        <section className="is-new" aria-label="New or changed">
          <h2>New or changed</h2>
          <div className="rows">
            {news.slice(0, all ? news.length : ROOM).map((page) => (
              <button type="button" className="page-row" key={keyOf(page)} onClick={() => onPage(page)}>
                <b>{page.title}</b>
                <span className="to-see">{markOf(page)}</span>
                <small>{page.news.map((it) => it.words).join(" · ") || page.kind}</small>
              </button>
            ))}
          </div>
          {!all && news.length > ROOM && (
            <button type="button" className="quiet" onClick={() => setAll((kept.all = true))}>
              {news.length - ROOM} more
            </button>
          )}
        </section>
      )}
      {!isLooking &&
        byKind(pages).map((kind) => (
          <section key={kind.name} aria-label={kind.name}>
            <h2>{kind.name}</h2>
            <div className="rows">
              {kind.pages.map((page) => (
                <PageRow key={keyOf(page)} page={page} mixed={false} onOpen={onPage} />
              ))}
            </div>
          </section>
        ))}
    </main>
  );
}

interface PageProps {
  page: Page;
  pages: Page[];
  notes: Listed[];
  cases: Case[];
  /** It isn't new any more. */
  onSeen: () => void;
  onNote: (note: Listed) => void;
  onCase: (it: Case) => void;
}

/** A page to read. Its pictures and its buttons are on the PC. */
export function PageOnPhone({ page, pages, notes, cases, onSeen, onNote, onCase }: PageProps) {
  const news = useNews(page, onSeen);
  const from = linksTo(page, pages);
  const its = notesOf(page, notes);
  const open = [...its.check, ...its.todo];
  const tested = casesOf(page, cases);
  return (
    <LinksToPages project={page.project}>
      <Crumb />
      <main className="open wiki-page">
        <div className="body">
          <div className="where">
            {news.isNew && <span className="status is-news">New</span>}
            <span className="status">
              <BookDots small /> <span className="caps">{page.kind}</span>
            </span>
            {page.version && <small>{page.version}</small>}
          </div>
          <h1 className={page.title.length > 90 ? "long" : undefined}>{page.title}</h1>
          {page.unreadable && <p role="alert">{page.unreadable}</p>}
          <WhatChanged news={news.changes} last={page.changed} />
          {page.where && (
            <div className="its-place">
              <span>{page.where}</span>
            </div>
          )}
          {page.about && <WikiText text={page.about} />}
          {page.sections
            .filter((section) => section.what !== "actions" || section.text)
            .map((section, index) => (
              <section key={index}>
                {section.name && <h2>{section.name}</h2>}
                {section.steps.length > 0 ? <PageSteps project={page.project} parts={toRead(section.steps)} running={[]} /> : <WikiText text={section.text} />}
              </section>
            ))}
          {tested.length > 0 && (
            <section>
              <h2>Test cases</h2>
              <div className="chips">
                {tested.map((it) => (
                  <button type="button" className="chip" key={it.name} onClick={() => onCase(it)}>
                    <CaseDots state={it.state} small />
                    <span>{it.title}</span>
                  </button>
                ))}
              </div>
            </section>
          )}
          {from.length > 0 && (
            <section>
              <h2>Pages that link here</h2>
              <PageLinks pages={from} />
            </section>
          )}
          {open.length > 0 && (
            <section>
              <h2>Notes</h2>
              <ul className="rows">
                {open.map((it) => (
                  <NoteRow key={it.id} listed={it} mixed={false} onOpen={() => onNote(it)} />
                ))}
              </ul>
            </section>
          )}
        </div>
      </main>
    </LinksToPages>
  );
}
