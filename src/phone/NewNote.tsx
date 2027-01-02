import { type ChangeEvent, useEffect, useRef, useState } from "react";
import { Crumb } from "../Crumb";
import { ImageDots } from "../dots";
import { PixelButton } from "../PixelButton";
import { draft, keepDraft } from "./drafts";
import { toSend } from "./picture";
import type { PhoneNow } from "./usePhone";
import "../styles/words-box.css";
import "./styles/notes.css";

interface Props {
  project: string;
  /** What it's called. */
  name: string;
  phone: PhoneNow;
  onSaved: () => void;
}

/** A note that's made on the phone: your words, and a picture if you choose one. The words are saved first. */
export function NewNote({ project, name, phone, onSaved }: Props) {
  const of = `new ${project}`;
  const [text, setText] = useState(() => draft(of));
  const [picture, setPicture] = useState<{ file: Blob; shown: string } | null>(null);
  /** The note's id, once the words are saved and the picture isn't yet. */
  const [id, setId] = useState("");
  const [saving, setSaving] = useState(false);
  const [problem, setProblem] = useState("");
  const files = useRef<HTMLInputElement>(null);
  const shown = picture?.shown;
  useEffect(() => () => void (shown && URL.revokeObjectURL(shown)), [shown]);

  async function choose(event: ChangeEvent<HTMLInputElement>) {
    const [chosen] = event.target.files ?? [];
    // The same one can be chosen again.
    event.target.value = "";
    if (!chosen) return;
    setProblem("");
    try {
      const file = await toSend(chosen);
      setPicture({ file, shown: URL.createObjectURL(file) });
    } catch (why) {
      setProblem(String(why));
    }
  }

  async function save() {
    setSaving(true);
    setProblem("");
    const problem = await send();
    setSaving(false);
    if (problem) setProblem(problem);
    else onSaved();
  }

  /** Gives what didn't work. */
  async function send(): Promise<string> {
    let its = id;
    if (!its) {
      const made = await phone.note(project, text);
      if (made.is !== "said") return phone.why(made);
      its = made.said.id;
      setId(its);
      keepDraft(of, "");
    }
    const problem = picture ? await phone.picture(project, its, picture.file) : "";
    return problem && `Your words are saved. ${problem}`;
  }

  return (
    <>
      <Crumb title={<h1>New note</h1>} />
      <main className="new-note">
        <div className="words-box">
          <textarea
            autoFocus
            aria-label="What's wrong?"
            placeholder="What's wrong?"
            value={text}
            readOnly={id !== ""}
            onChange={(event) => {
              setText(event.target.value);
              keepDraft(of, event.target.value);
            }}
          />
        </div>
        {picture && (
          <div className="its-picture">
            <img src={picture.shown} alt="The one you chose" />
          </div>
        )}
        <div className="actions">
          <PixelButton accent disabled={saving || !text.trim()} onClick={() => void save()}>
            {id ? "Send the picture again" : "Save"}
          </PixelButton>
          {id ? (
            <button type="button" className="quiet" onClick={onSaved}>
              Leave it out
            </button>
          ) : (
            <button type="button" className="pixel" disabled={saving} onClick={() => (picture ? setPicture(null) : files.current?.click())}>
              <ImageDots /> <span className="caps">{picture ? "Remove the picture" : "Add a picture"}</span>
            </button>
          )}
          <input ref={files} type="file" accept="image/*" hidden aria-label="A picture" onChange={(event) => void choose(event)} />
        </div>
        {problem ? (
          <p className="wrong" role="alert">
            {problem}
          </p>
        ) : (
          <p className="kept">It goes to {name}, with your new notes.</p>
        )}
      </main>
    </>
  );
}
