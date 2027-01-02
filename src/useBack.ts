import { createContext, useContext } from "react";
import type { Spot } from "./usePlaces";

export interface Back {
  /** What it goes back to. */
  to: string;
  /** What that is, if it isn't a place in the menu. */
  is?: Spot["is"] | undefined;
  onBack: () => void;
}

/** The way back from what's open. Nothing at a place that the menu goes to. */
export const WayBack = createContext<Back | null>(null);

export const useBack = () => useContext(WayBack);
