import { useState } from "react";
import type { Listed } from "../api";
import { BeforeAfter } from "../BeforeAfter";
import { Noted, Seers } from "../By";
import { Crumb } from "../Crumb";
import { DoFirst } from "../DoFirst";
import { byBranch } from "../lib/checking";
import { keyOf } from "../lib/notes";
import { NoteDetails } from "../NoteDetails";
import { Pictures } from "../Pictures";
import { StatusLabel } from "../StatusLabel";
import { Steer } from "../Steer";
import { Tries } from "../Tries";
import { useShot } from "../useShot";
import { Verdict } from "../Verdict";
import { WordsBox } from "../WordsBox";
import { draft, keepDraft } from "./drafts";
import { Said, type Undo } from "./Said";
import type { PhoneNow } from "./usePhone";
import "../styles/open-note.css";
import "../styles/one-note.css";
import "./styles/notes.css";

interface Props {
  listed: Listed;
  /** The list it was opened from. Empty if it was something else. */
  among: Listed[];
  onTurn: (note: Listed) => void;
  phone: PhoneNow;
  /** You've answered it. */
  onSaid: (isWrong: boolean) => void;
  undo: Undo | undefined;
}

/** A note: what you saw, what you said, and what Claude did. If that's there to check, the two answers are under it. */
export function NoteOnPhone({ listed, among, onTurn, phone, onSaid, undo }: Props) {
  const { note } = listed;
  const key = keyOf(listed);
  const isCheck = note.status === "check";
  const typed = isCheck ? draft(key) : "";
  const [isWrong, setWrong] = useState(typed !== "");
  const [problem, setProblem] = useState("");
  const shot = useShot();
  const [branch] = byBranch([listed]);
  const at = among.findIndex((it) => keyOf(it) === key);
  const to = (it: Listed | undefined) => it && (() => onTurn(it));
  const isLong = note.text.length > 90;

  async function sendBack(text: string) {
    setProblem("");
    const problem = await phone.stillWrong(listed, text);
    if (problem) return setProblem(problem);
    keepDraft(key, "");
    onSaid(true);
  }

  function cancel() {
    keepDraft(key, "");
    setWrong(false);
  }

  return (
    <>
      <Crumb>{at >= 0 && <Steer words={`${at + 1} of ${among.length}`} onBefore={to(among[at - 1])} onAfter={to(among[at + 1])} still={isWrong} />}</Crumb>
      <main className={isCheck && isWrong ? "one-note typing-now" : "one-note"}>
        {isCheck ? <BeforeAfter listed={listed} /> : <Pictures listed={listed} shot={shot} />}
        <div className="body">
          {isCheck ? (
            <Noted listed={listed} />
          ) : (
            <div className="where">
              <StatusLabel status={note.status} />
              <Seers listed={listed} />
            </div>
          )}
          <h1 className={isLong ? "long" : undefined}>{listed.unreadable ? "This note can't be read" : note.text}</h1>
          {note.problem && <p className="missing">{note.problem}</p>}
          <Tries listed={listed} />
          {note.fix && (
            <section>
              <h2>What Claude changed</h2>
              <p>{note.fix}</p>
            </section>
          )}
          {isCheck && branch && <DoFirst branch={branch} />}
          <NoteDetails listed={listed} parts={[]} running={[]} branch={note.fixBranch} shot={isCheck ? undefined : shot} />
        </div>
        {isCheck && (
          <div className="answer">
            {isWrong ? (
              <>
                <WordsBox said={typed} asks="What's still wrong?" onType={(text) => keepDraft(key, text)} onSend={sendBack} onCancel={cancel}>
                  <span className="caps">Send back to Claude</span>
                </WordsBox>
                {problem && (
                  <p className="wrong" role="alert">
                    {problem}
                  </p>
                )}
              </>
            ) : (
              <>
                {undo && <Said {...undo} />}
                <div className="actions">
                  <Verdict
                    onFixed={() => onSaid(false)}
                    onWrong={() => setWrong(true)}
                  />
                </div>
              </>
            )}
          </div>
        )}
      </main>
    </>
  );
}
