import { createContext, useContext } from "react";

/** The pages that links in a text can go to. */
export interface Linking {
  /** Their titles, by their names. */
  titles: Map<string, string>;
  onPage: (name: string) => void;
}

/** Outside of the wiki a link is only its words. */
export const Linked = createContext<Linking | null>(null);

export const useLinking = () => useContext(Linked);
