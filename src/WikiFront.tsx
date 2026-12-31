import { useState } from "react";
import { BookDots } from "./dots";
import { isNews, keyOf, markOf } from "./lib/wiki";
import { pictureOf } from "./lib/wikiPictures";
import type { Page } from "./wikiApi";
import "./styles/page-top.css";
import "./styles/wiki-front.css";

/** Beside the list until you open a page: what's new or changed, with what's different. */
export function WikiFront({ pages, onOpen }: { pages: Page[]; onOpen: (page: Page) => void }) {
  const news = pages.filter((it) => !it.archived && isNews(it));
  return (
    <main className="wiki-front">
      <header className="page-top">
        <h1>{news.length > 0 ? "New or changed" : "Wiki"}</h1>
      </header>
      {news.length === 0 && (
        <p className="nothing-new">
          <BookDots /> You&apos;ve seen every page. Choose one, or press / to find it.
        </p>
      )}
      <div className="page-cards">
        {news.map((page) => (
          <button type="button" className="card" key={keyOf(page)} onClick={() => onOpen(page)}>
            <PagePicture page={page} />
            <span className="words">
              <small>
                <span className="to-see">{markOf(page)}</span> {page.kind}
              </small>
              <strong>{page.title}</strong>
              <span className="what-is-new">{page.news.map((it) => it.words).join(" · ") || page.about}</span>
            </span>
          </button>
        ))}
      </div>
    </main>
  );
}

/** The page's first picture, or an open book. */
export function PagePicture({ page }: { page: Page }) {
  const [failed, setFailed] = useState(false);
  const file = page.pictures[0]?.file;
  return (
    <span className="page-picture">
      {file && !failed ? (
        <img src={pictureOf(page, file)} alt="" loading="lazy" decoding="async" onError={() => setFailed(true)} />
      ) : (
        <BookDots />
      )}
    </span>
  );
}
