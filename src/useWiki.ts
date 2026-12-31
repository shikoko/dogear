import { createContext, useContext } from "react";
import type { Page } from "./wikiApi";

interface WikiThere {
  /** Every page of every project, without the ones in the archive. */
  pages: Page[];
  /** Opens it. */
  onPage: (page: Page) => void;
}

/** The pages that anything in the notebook can be about. */
export const WikiThere = createContext<WikiThere>({ pages: [], onPage: () => {} });

export const useWiki = () => useContext(WikiThere);
