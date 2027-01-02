import { useEffect, useMemo, useState } from "react";
import * as api from "./api";
import { BeforeAfter } from "./BeforeAfter";
import { ByYou, Noted } from "./By";
import { Crumb } from "./Crumb";
import { DoFirst } from "./DoFirst";
import { UpdateFirst } from "./FixVersion";
import { JustDone } from "./JustDone";
import { answered, asChecked, byBranch, nextAfter, sentBack } from "./lib/checking";
import { copyText } from "./lib/clipboard";
import { testedIn } from "./lib/locks";
import { forClaude, keyOf } from "./lib/notes";
import { wayThere } from "./lib/there";
import { NoteDetails } from "./NoteDetails";
import { NoteMore } from "./NoteMore";
import type { Plan } from "./planApi";
import { Steer } from "./Steer";
import { StillWrong } from "./StillWrong";
import { Summary } from "./Summary";
import { TakeMeThere } from "./TakeMeThere";
import { TestedBy } from "./Taken";
import { Tries } from "./Tries";
import { useKeys } from "./useKeys";
import { Verdict } from "./Verdict";
import "./styles/open-note.css";
import "./styles/one-note.css";

interface Props {
  /** The notes to go through, and the ones that don't wait for you too. */
  notes: api.Listed[];
  /** You came for one of them, and not to go through them all. */
  alone: boolean;
  /** The key of the one that's open. Empty at the end, where all the answers are. */
  at: string;
  onOpen: (key: string) => void;
  /** The project's. Somebody else can be on the one that a note is tested in. */
  plans: Plan[];
  /** The notes you've answered in this round, by their keys, the last one last. */
  done: string[];
  onDone: (done: string[]) => void;
  change: (asked: Promise<void>) => Promise<boolean>;
  /** The versions of the apps that are running. */
  running: api.Running[];
  /** The parts of the app that a note's project has. */
  partsOf: (listed: api.Listed) => string[];
  /** Goes to the film that a note is about, if there is one. */
  toFilm: (listed: api.Listed) => (() => void) | undefined;
  /** To the other notes. */
  onBack: () => void;
}

/** Goes through what Claude fixed, one note at a time. Notes on the same branch come one after another. The ones you've
    answered stay, so that you can go back and change your answer, and all of them are shown together at the end. */
export function Checking({ notes, alone, at: picked, onOpen, plans, done, onDone, change, running, partsOf, toFilm, onBack }: Props) {
  const [wrong, setWrong] = useState(false);

  const branches = byBranch(notes.filter((it) => it.note.status === "check" || (done.includes(keyOf(it)) && answered(it))));
  const all = branches.flatMap((branch) => branch.notes);
  const left = all.some((it) => it.note.status === "check");
  const open = all.find((it) => keyOf(it) === picked) ?? all.find((it) => it.note.status === "check");
  const branch = branches.find((it) => open && it.notes.includes(open));
  const seen = useMemo(() => open && asChecked(open), [open]);

  // What Undo takes back: the answer to this note, or the last one you gave.
  const last = done.flatMap((key) => all.filter((it) => keyOf(it) === key && answered(it))).at(-1);
  const back = open && answered(open) ? open : last;

  const testing = open && testedIn(plans, open);

  // Stays on this one when Claude finishes another.
  const key = open ? keyOf(open) : "";
  useEffect(() => {
    if (key && key !== picked) onOpen(key);
  }, [key, picked, onOpen]);

  function show(listed: api.Listed | undefined) {
    onOpen(listed ? keyOf(listed) : "");
    setWrong(false);
  }

  async function answer(listed: api.Listed, asked: Promise<void>) {
    // First, so that the note doesn't go away for a moment. Until its answer is saved, this does nothing.
    onDone([...done.filter((key) => key !== keyOf(listed)), keyOf(listed)]);
    if (!(await change(asked))) return;
    if (alone) setWrong(false);
    else show(nextAfter(all, listed));
  }

  function fixed() {
    if (!open || testing || open.note.status === "fixed") return;
    void answer(open, sentBack(open) ? api.checkAgain(open).then(() => api.closeNote(open)) : api.closeNote(open));
  }

  async function sendBack(listed: api.Listed, text: string) {
    await copyText(forClaude([listed]));
    // What you said before is taken back first, or both would be in the note.
    if (sentBack(listed)) await api.checkAgain(listed);
    await api.sendBack(listed, text);
  }

  async function undo() {
    if (back && (await change(api.checkAgain(back)))) show(back);
  }

  async function remove(listed: api.Listed) {
    const next = nextAfter(all, listed);
    if ((await change(api.deleteNote(listed))) && next && next !== listed) show(next);
  }

  const at = open ? all.indexOf(open) : all.length;
  const to = (listed: api.Listed | undefined) => listed && (() => show(listed));
  const end = left || alone ? undefined : () => show(undefined);
  const before = to(all[at - 1]);
  const after = to(all[at + 1]) ?? (open && end);
  useKeys(
    wrong && !testing
      ? null
      : {
          arrowleft: () => before?.(),
          arrowright: () => after?.(),
          f: fixed,
          w: () => open && !testing && setWrong(true),
          "ctrl+z": () => void undo(),
        },
  );
  const steer = !alone && (
    <Steer
      words={open ? `${at + 1} of ${all.length}` : `All ${all.length}`}
      onBefore={before}
      onAfter={after}
      after={all[at + 1] || !end ? "Next note" : "All your answers"}
      still={wrong}
    />
  );

  if (!open || !branch || !seen) {
    return (
      <>
        <Crumb title={<b>All checked</b>}>{steer}</Crumb>
        <main className="one-note">
          <Summary notes={all} change={change} onOpen={show} onBack={onBack} />
        </main>
      </>
    );
  }
  const said = sentBack(open) ? open.note.stillWrong?.at(-1)?.text : undefined;
  const { note } = seen;
  return (
    <>
      <Crumb>{steer}</Crumb>
      <main className="one-note">
        <BeforeAfter key={keyOf(open)} listed={seen} keys={!wrong} />
        {/* Only this scrolls, so that everything else stays where it is from note to note. */}
        <div className="body" key={`${keyOf(open)} words`}>
          <h1 className={note.text.length > 90 ? "long" : undefined}>{note.text}</h1>
          <Noted listed={seen} />
          <UpdateFirst listed={seen} apps={running} />
          <DoFirst branch={branch} />
          {note.problem && <p className="missing">{note.problem}</p>}
          <Tries listed={seen} />
          <section>
            <h2>What Claude changed</h2>
            <p>{note.fix || "Claude didn't say."}</p>
          </section>
          {said && (
            <section>
              <h2>
                <ByYou project={open.project} by={open.note.stillWrong?.at(-1)?.by} you="What you said is still wrong" other={(name) => <>What {name} said is still wrong</>} />
              </h2>
              <p>{said}</p>
            </section>
          )}
          <NoteDetails listed={seen} parts={partsOf(open)} running={running} change={change} onFilm={toFilm(open)} />
        </div>
        <div className="answer">
          {wrong && !testing ? (
            <StillWrong said={said} onSend={(text) => answer(open, sendBack(open, text))} onCancel={() => setWrong(false)} />
          ) : (
            <div className="actions">
              {testing ? (
                <TestedBy plan={testing} />
              ) : (
                <Verdict
                  keys={["F", "W"]}
                  answer={answered(open) ? (sentBack(open) ? "wrong" : "fixed") : undefined}
                  onFixed={fixed}
                  onWrong={() => setWrong(true)}
                />
              )}
              {back && (
                <JustDone
                  key={`${keyOf(back)} ${back === open}`}
                  listed={back}
                  here={back === open}
                  all={all}
                  change={change}
                  onUndo={() => void undo()}
                  onAll={end}
                />
              )}
              <span className="tail">
                <TakeMeThere key={`${keyOf(open)} there`} way={wayThere(open, running)} change={change} keys />
                <NoteMore key={`${keyOf(open)} more`} listed={open} change={change} onDelete={() => void remove(open)} />
              </span>
            </div>
          )}
        </div>
      </main>
    </>
  );
}
