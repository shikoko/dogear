import type { ReactNode } from "react";
import * as api from "./api";
import { PeopleDots, TickDots } from "./dots";
import { when } from "./lib/notes";
import { Name } from "./Name";
import { useWho } from "./useWho";
import "./styles/pixel-button.css";
import "./styles/by.css";

interface Props {
  project: string;
  /** The number that's kept with it. */
  by: number | undefined;
}

/** Who did something, in a project that others are in too. */
export function By({ project, by }: Props) {
  const who = useWho()(project, by);
  return who ? <Name person={who.person} you={who.you} /> : null;
}

/** Who made a note, and who saw the same. */
export const Seers = ({ listed: { project, note } }: { listed: api.Listed }) => (
  <>
    <By project={project} by={note.by} />
    {note.also?.map((it) => <By key={it.by} project={project} by={it.by} />)}
  </>
);

/** The same with when it was made, for where its other labels aren't. */
export function Noted({ listed }: { listed: api.Listed }) {
  const { project, note } = listed;
  if (!useWho()(project, note.by)) return null;
  return (
    <div className="noted">
      <Seers listed={listed} /> <span>{when(note.at)}</span>
    </div>
  );
}

/** Words about you, or else the same with somebody's name in them. */
export function ByYou({ project, by, you, other }: Props & { you: string; other: (name: ReactNode) => ReactNode }) {
  const who = useWho()(project, by);
  return who && !who.you ? other(<Name person={who.person} />) : you;
}

/** For a note of somebody else's: you saw it too, so you don't have to write it down again. */
export function SameHere({ listed, change }: { listed: api.Listed; change: (asked: Promise<void>) => Promise<boolean> }) {
  const who = useWho();
  const { project, note } = listed;
  const made = who(project, note.by);
  if (!made || made.you) return null;
  const saw = !!note.also?.some(({ by }) => who(project, by)?.you);
  return (
    <button
      type="button"
      className="pixel"
      title={saw ? "Take it back" : "You saw it too, so you don't have to write it down again"}
      aria-pressed={saw}
      onClick={() => void change(api.sameHere(listed, !saw))}
    >
      {saw ? <TickDots /> : <PeopleDots />} <span className="caps">{saw ? "You saw it too" : "Same here"}</span>
    </button>
  );
}
