import { createContext, useContext } from "react";

export interface Back {
  /** What it goes back to. */
  to: string;
  onBack: () => void;
}

/** The way back from what's open. Nothing at a place that the menu goes to. */
export const WayBack = createContext<Back | null>(null);

export const useBack = () => useContext(WayBack);
