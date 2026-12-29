import type { ReactNode } from "react";
import type { SharedProject } from "./peopleApi";
import { Names } from "./useNameOf";
import { Shared } from "./useWho";

interface Props {
  /** What you call the projects, by their folders' names. */
  names: Record<string, string>;
  shared: SharedProject[];
  children: ReactNode;
}

/** What every page may need to say what a project, or somebody, is called. */
export const Known = ({ names, shared, children }: Props) => (
  <Names value={names}>
    <Shared value={shared}>{children}</Shared>
  </Names>
);
