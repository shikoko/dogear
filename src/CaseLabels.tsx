import { type FormEvent, useEffect, useRef, useState } from "react";
import { type Case, labelCase } from "./caseApi";
import { Chip, Label } from "./Chip";
import { ChoosePage } from "./ChoosePage";
import { PencilDots } from "./dots";
import { type CaseWord, type CaseWords } from "./lib/caseWords";
import { plain } from "./lib/labels";
import { PageChip } from "./PageChip";
import { PixelButton } from "./PixelButton";
import { useWiki } from "./useWiki";

interface Props {
  it: Case;
  /** What the project's other test cases have, to choose from. */
  words: CaseWords;
  change: (asked: Promise<void>) => Promise<boolean>;
}

const WORDS: { key: CaseWord; name: string; first: string; another: string }[] = [
  { key: "type", name: "Type", first: "What kind of test it is", another: "Another type" },
  { key: "part", name: "Part", first: "The part of the app it's about", another: "Another part" },
  { key: "about", name: "Person or place", first: "The person or place it's about", another: "Another person or place" },
];

/** What a test case is about, with the pages of the wiki that it belongs to, and a way to say it yourself. */
export function CaseLabels({ it, words, change }: Props) {
  const [changing, setChanging] = useState(false);
  const { pages } = useWiki();
  if (changing) return <Choose it={it} words={words} change={change} onEnd={() => setChanging(false)} />;
  // A page says it, too.
  const onPage = pages.some((page) => page.project === it.project && it.pages.includes(page.name) && plain(page.title) === plain(it.about));
  return (
    <div className="labels">
      {[it.type, it.part, onPage ? "" : it.about].filter(Boolean).map((words) => (
        <Label key={words} words={words} />
      ))}
      {it.pages.map((name) => (
        <PageChip key={name} project={it.project} name={name} />
      ))}
      <button type="button" className="chip quiet" title="Change the labels. Claude leaves the ones you choose as they are." onClick={() => setChanging(true)}>
        <PencilDots />
        <span>Change</span>
      </button>
    </div>
  );
}

const NOTHING = { type: "", part: "", about: "" };

function Choose({ it, words, change, onEnd }: Props & { onEnd: () => void }) {
  const [typed, setTyped] = useState(NOTHING);
  const [saving, setSaving] = useState(false);
  const panel = useRef<HTMLFormElement>(null);
  useEffect(() => {
    // Its end can be below the edge of the window.
    void panel.current?.scrollIntoView({ block: "nearest" });
  }, []);

  async function save(labels: Parameters<typeof labelCase>[1]) {
    setSaving(true);
    const worked = await change(labelCase(it, labels));
    setSaving(false);
    return worked;
  }

  /** Enter in a field, or Done: all that you typed at once. */
  async function finish(event: FormEvent) {
    event.preventDefault();
    const said = Object.fromEntries(Object.entries(typed).filter(([, text]) => text.trim()));
    if (!saving && (Object.keys(said).length === 0 || (await save(said)))) onEnd();
  }

  return (
    <form className="filters choose" ref={panel} onSubmit={(event) => void finish(event)} onKeyDown={(event) => event.key === "Escape" && onEnd()}>
      {WORDS.map(({ key, name, first, another }) => (
        <section key={key} aria-label={name}>
          <h2>{name}</h2>
          {words[key].length > 0 && (
            <div className="chips">
              {words[key].map((one) => {
                const on = plain(one) === plain(it[key]);
                // It always has a type and a part.
                const none = on && key !== "about" ? null : on ? "" : one;
                return <Chip key={one} words={one} on={on} disabled={saving} onClick={() => none !== null && void save({ [key]: none })} />;
              })}
            </div>
          )}
          <div className="another">
            <input
              aria-label={words[key].length > 0 ? another : first}
              placeholder={words[key].length > 0 ? another : first}
              value={typed[key]}
              maxLength={30}
              onChange={(event) => setTyped({ ...typed, [key]: event.target.value })}
            />
          </div>
        </section>
      ))}
      <ChoosePage
        project={it.project}
        has={it.pages}
        several
        onPut={(name, on) => save({ pages: on ? [...it.pages, name] : it.pages.filter((one) => one !== name) })}
      />
      <PixelButton submits disabled={saving}>
        Done
      </PixelButton>
    </form>
  );
}
