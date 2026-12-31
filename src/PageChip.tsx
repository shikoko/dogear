import { type ReactNode, useMemo } from "react";
import { BookDots } from "./dots";
import { Linked } from "./useLinking";
import { useWiki } from "./useWiki";
import "./styles/chips.css";

/** The page of the wiki that a note or a step is about. A click opens it. Nothing if it isn't there. */
export function PageChip({ project, name }: { project: string; name: string | undefined }) {
  const { pages, onPage } = useWiki();
  const page = name && pages.find((it) => it.project === project && it.name === name);
  if (!page) return null;
  return (
    <button type="button" className="chip" title="Open this page of the wiki" onClick={() => onPage(page)}>
      <BookDots small />
      <span>{page.title}</span>
    </button>
  );
}

/** Links in the texts in here go to the pages of this project's wiki. */
export function LinksToPages({ project, children }: { project: string; children: ReactNode }) {
  const { pages, onPage } = useWiki();
  const linking = useMemo(() => {
    const its = new Map(pages.filter((it) => it.project === project).map((it) => [it.name, it]));
    return {
      titles: new Map([...its].map(([name, it]) => [name, it.title])),
      onPage: (name: string) => {
        const page = its.get(name);
        if (page) onPage(page);
      },
    };
  }, [pages, onPage, project]);
  return <Linked value={linking}>{children}</Linked>;
}
