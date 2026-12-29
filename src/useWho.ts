import { createContext, useContext } from "react";
import { personOf, SHARER } from "./lib/people";
import type { Person, SharedProject } from "./peopleApi";

/** The projects that others are in too. */
export const Shared = createContext<SharedProject[]>([]);

export interface Who {
  person: Person;
  you: boolean;
}

/** The project, if others are in it too. */
export const useShared = (project: string) => useContext(Shared).find((it) => it.project === project && it.people.length > 1);

/** Gives who did something in a project, from the number that's kept with it. What has none is from before the others came.
    Nothing while you're the only one there. */
export function useWho() {
  const shared = useContext(Shared);
  return (project: string, by: number = SHARER): Who | undefined => {
    const its = shared.find((it) => it.project === project);
    if (!its || its.people.length < 2) return undefined;
    return { person: personOf(its, by), you: by === its.me };
  };
}
