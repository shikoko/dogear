import { type KeyboardEvent, useEffect, useMemo, useRef, useState } from "react";
import { FindDots } from "./dots";
import { find, keyOf, nearFirst } from "./lib/wiki";
import type { Page } from "./wikiApi";
import { PageRow } from "./WikiList";
import "./styles/wiki-list.css";
import "./styles/box-pages.css";

interface Props {
  /** The project's, without the ones in the archive. */
  pages: Page[];
  /** Where you are in the app. Its pages come first. */
  area: string;
  /** The name of the page that a note belongs to, if you're choosing one for it. Then there's also "No page". */
  of?: string;
  /** Without a name it's no page. */
  onPick: (name: string) => void;
}

/** The pages in the small box: type to find one, and Enter opens it. */
export function BoxPages({ pages, area, of, onPick }: Props) {
  const [said, setSaid] = useState("");
  /** The key of the one that you've gone to with the arrows. */
  const [at, setAt] = useState("");
  const list = useRef<HTMLDivElement>(null);
  const looking = said.trim() !== "";
  const groups = useMemo(() => nearFirst(pages, area), [pages, area]);
  const inOrder = useMemo(() => groups.flatMap((group) => group.pages), [groups]);
  const hits = useMemo(() => (looking ? find(inOrder, said) : []), [inOrder, looking, said]);
  const shown = looking ? hits.map((it) => it.page) : inOrder;
  /** The one that Enter opens. Before you do anything that's the note's page, or else the first one. */
  const on = shown.find((it) => keyOf(it) === at) ?? (looking ? undefined : shown.find((it) => it.name === of)) ?? shown[0];
  const moved = looking || !!at || !!of;
  const row = (page: Page) => (
    <PageRow key={keyOf(page)} page={page} hit={hits.find((it) => it.page === page)} on={page === on} mixed={false} onOpen={() => onPick(page.name)} />
  );
  useEffect(() => {
    if (moved) list.current?.querySelector('[aria-current="true"]')?.scrollIntoView({ block: "nearest" });
  }, [on, moved]);

  function onKey(event: KeyboardEvent) {
    if (event.nativeEvent.isComposing) return;
    const way = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (way) {
      const to = shown[(on ? shown.indexOf(on) : 0) + way];
      if (to) setAt(keyOf(to));
    } else if (event.key === "Enter") {
      // Enter that opened the box, or that's held down, isn't for the first page.
      if (!event.repeat && on) onPick(on.name);
    } else if (event.key === "Escape" && said) {
      event.stopPropagation();
      setSaid("");
    } else return;
    event.preventDefault();
  }
  return (
    <div className="box-pages wiki-list">
      <div className="finds">
        <label>
          <FindDots />
          <input
            autoFocus
            type="text"
            value={said}
            placeholder="Find a page"
            aria-label="Find a page"
            spellCheck={false}
            onChange={(event) => {
              setSaid(event.target.value);
              setAt("");
            }}
            onKeyDown={onKey}
          />
        </label>
        {of && (
          <button type="button" className="quiet" onMouseDown={(event) => event.preventDefault()} onClick={() => onPick("")}>
            No page
          </button>
        )}
      </div>
      <div className="its-pages" ref={list}>
        {looking && shown.map(row)}
        {looking && shown.length === 0 && <p className="kept">No page has that.</p>}
        {!looking &&
          groups.map((group) => (
            <section key={group.name} aria-label={group.name}>
              <h2 className="group">
                <span className="caps">{group.name}</span>
              </h2>
              {group.pages.map(row)}
            </section>
          ))}
      </div>
    </div>
  );
}
