import { type ComponentProps, useState } from "react";
import * as api from "./api";
import type { Case } from "./caseApi";
import { Checking } from "./Checking";
import type { Film } from "./filmApi";
import { answered } from "./lib/checking";
import { wordsOf } from "./lib/caseWords";
import { filmOf, keyOf as filmKey } from "./lib/films";
import { partsOf } from "./lib/labels";
import { testedIn } from "./lib/locks";
import { keyOf } from "./lib/notes";
import { OpenNote } from "./OpenNote";
import type { Plan } from "./planApi";
import type { NoteList, NoteLook } from "./useNoteLook";

interface Props {
  /** The key of the one that's open. Empty at the end of a round of checking. */
  at: string;
  /** The page of the notes you opened it from, to go on to the next one there. */
  among: api.Status | undefined;
  /** Everyone's. */
  notes: api.Listed[];
  list: NoteList;
  look: NoteLook;
  plans: Plan[];
  films: Film[];
  cases: Case[];
  running: api.Running[];
  change: (asked: Promise<void>) => Promise<boolean>;
  /** To another one, in the place of this one. */
  onSwap: (key: string) => void;
  onFilm: (film: string, from: string) => void;
  /** To the other notes. */
  onBack: () => void;
}

/** A note that's open: to check it if it waits for you, or else to read it, change it and copy it. */
export function OneNote({ at, among, notes, list, look, plans, films, cases, running, change, onSwap, onFilm, onBack }: Props) {
  /** You've just answered this one, which copied it if it's still wrong. */
  const [given, setGiven] = useState("");
  /** You're typing in this one. It stays as it is then, also when Claude answers meanwhile. */
  const [typing, setTyping] = useState<string | null>(null);
  const { done, setDone } = look;
  const listed = notes.find((it) => keyOf(it) === at);
  const inRound = among === "check" && typing !== at && (!listed || listed.note.status === "check" || (done.includes(at) && answered(listed)));
  const ofProject = (project: string) => notes.filter((it) => it.project === project);
  const its = {
    change,
    running,
    partsOf: ({ project }: api.Listed) => wordsOf(cases.filter((it) => it.project === project), partsOf(ofProject(project))).part,
    toFilm: (it: api.Listed) => (films.some((film) => filmKey(film) === filmOf(it)) ? () => onFilm(filmOf(it), keyOf(it)) : undefined),
  };
  if (inRound) return <Checking {...its} notes={list.fit} alone={false} at={at} onOpen={onSwap} plans={plans} done={done} onDone={setDone} onBack={onBack} />;
  if (!listed) return null;
  if (listed.note.status === "check" && typing !== at) {
    return <Checking {...its} key={at} notes={[listed]} alone at={at} onOpen={() => {}} plans={plans} done={[]} onDone={() => setGiven(at)} onBack={onBack} />;
  }
  return (
    <Reading
      key={at}
      {...its}
      listed={listed}
      others={among ? list.groups(among).flatMap((it) => it.notes) : []}
      onSwap={onSwap}
      testing={testedIn(plans, listed)}
      parts={its.partsOf(listed)}
      onFilm={its.toFilm(listed)}
      given={given === at}
      onTyping={(typing) => setTyping(typing ? at : null)}
      onDelete={() => void change(api.deleteNote(listed))}
    />
  );
}

interface ReadingProps extends Omit<ComponentProps<typeof OpenNote>, "steps"> {
  /** The ones it was listed with. */
  others: api.Listed[];
  onSwap: (key: string) => void;
}

/** One that doesn't wait for you, with the arrows to the others. Once you've copied a new one, it isn't among them any more,
    and the next one is still one press away. */
function Reading({ others, onSwap, ...its }: ReadingProps) {
  const at = others.findIndex((it) => keyOf(it) === keyOf(its.listed));
  const [was, setWas] = useState(at);
  if (at >= 0 && at !== was) setWas(at);
  const to = (listed: api.Listed | undefined) => listed && (() => onSwap(keyOf(listed)));
  const steps = was >= 0 && others.length > 0 ? { words: at < 0 ? "" : `${at + 1} of ${others.length}`, onBefore: to(others[was - 1]), onAfter: to(others[at < 0 ? was : at + 1]) } : undefined;
  return <OpenNote {...its} steps={steps} />;
}
