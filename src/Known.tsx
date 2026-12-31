import { type ReactNode, useMemo } from "react";
import type { SharedProject } from "./peopleApi";
import { Names } from "./useNameOf";
import { WikiThere } from "./useWiki";
import { Shared } from "./useWho";
import type { Page } from "./wikiApi";

interface Props {
  /** What you call the projects, by their folders' names. */
  names: Record<string, string>;
  shared: SharedProject[];
  /** Every page of every wiki. */
  pages: Page[];
  onPage: (page: Page) => void;
  children: ReactNode;
}

/** What every page may need to say what a project, or somebody, is called, and which page of the wiki something is about. */
export function Known({ names, shared, pages, onPage, children }: Props) {
  const wiki = useMemo(() => ({ pages: pages.filter((it) => !it.archived), onPage }), [pages, onPage]);
  return (
    <Names value={names}>
      <Shared value={shared}>
        <WikiThere value={wiki}>{children}</WikiThere>
      </Shared>
    </Names>
  );
}
