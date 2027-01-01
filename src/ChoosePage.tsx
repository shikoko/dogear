import { type KeyboardEvent, useState } from "react";
import { Chip } from "./Chip";
import { find } from "./lib/wiki";
import { useWiki } from "./useWiki";

/** So many show for what you type. More words find the others. */
const MOST = 8;

interface Props {
  project: string;
  /** The names of the pages it belongs to now. */
  has: string[];
  /** It can belong to several at once. */
  several?: boolean;
  /** Puts it on a page, or takes it away from one. */
  onPut: (name: string, on: boolean) => Promise<boolean>;
}

/** Which page of the wiki something belongs to. Pressing one it has takes it away. */
export function ChoosePage({ project, has, several = false, onPut }: Props) {
  const [text, setText] = useState("");
  const [saving, setSaving] = useState(false);
  const pages = useWiki().pages.filter((it) => it.project === project);
  if (pages.length === 0) return null;
  const now = pages.filter((it) => has.includes(it.name));
  const found = text.trim() ? find(pages, text).slice(0, MOST) : [];
  const shown = [...now, ...found.map((it) => it.page).filter((it) => !now.includes(it))];
  const asks = several ? "The pages of the wiki it belongs to" : "The page of the wiki it belongs to";

  async function put(name: string, on: boolean) {
    if (saving) return;
    setSaving(true);
    if (await onPut(name, on)) setText("");
    setSaving(false);
  }
  function onKey(event: KeyboardEvent) {
    const [first] = found;
    if (event.key !== "Enter" || event.nativeEvent.isComposing || !text.trim()) return;
    // Only Done closes it all.
    event.preventDefault();
    if (first) void put(first.page.name, true);
  }
  return (
    <section aria-label={several ? "Pages" : "Page"}>
      <h2>{several ? "Pages" : "Page"}</h2>
      {shown.length > 0 && (
        <div className="chips">
          {shown.map((it) => {
            const on = now.includes(it);
            return <Chip key={it.name} words={it.title} on={on} disabled={saving} onClick={() => void put(it.name, !on)} />;
          })}
        </div>
      )}
      {text.trim() && found.length === 0 && <p>No page has that.</p>}
      <div className="another">
        <input aria-label="Find a page" placeholder={now.length > 0 ? "Another page" : asks} value={text} spellCheck={false} onChange={(event) => setText(event.target.value)} onKeyDown={onKey} />
      </div>
    </section>
  );
}
