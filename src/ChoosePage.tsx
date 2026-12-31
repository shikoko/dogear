import { type KeyboardEvent, useState } from "react";
import type { Listed } from "./api";
import { Chip } from "./Chip";
import { find } from "./lib/wiki";
import { useWiki } from "./useWiki";
import { putOnPage } from "./wikiApi";

/** So many show for what you type. More words find the others. */
const MOST = 8;

interface Props {
  listed: Listed;
  change: (asked: Promise<void>) => Promise<boolean>;
}

/** Which page of the wiki the open note belongs to. Pressing the one it has takes it away. */
export function ChoosePage({ listed, change }: Props) {
  const [text, setText] = useState("");
  const [saving, setSaving] = useState(false);
  const pages = useWiki().pages.filter((it) => it.project === listed.project);
  if (pages.length === 0) return null;
  const now = pages.find((it) => it.name === listed.note.page);
  const found = text.trim() ? find(pages, text).slice(0, MOST) : [];
  const shown = [...(now ? [now] : []), ...found.map((it) => it.page).filter((it) => it !== now)];

  async function put(name: string) {
    if (saving) return;
    setSaving(true);
    if (await change(putOnPage(listed, name))) setText("");
    setSaving(false);
  }
  function onKey(event: KeyboardEvent) {
    const [first] = found;
    if (event.key !== "Enter" || event.nativeEvent.isComposing || !text.trim()) return;
    // Only Done closes it all.
    event.preventDefault();
    if (first) void put(first.page.name);
  }
  return (
    <section aria-label="Page">
      <h2>Page</h2>
      {shown.length > 0 && (
        <div className="chips">
          {shown.map((it) => (
            <Chip key={it.name} words={it.title} on={it === now} disabled={saving} onClick={() => void put(it === now ? "" : it.name)} />
          ))}
        </div>
      )}
      {text.trim() && found.length === 0 && <p>No page has that.</p>}
      <div className="another">
        <input aria-label="Find a page" placeholder={now ? "Another page" : "The page of the wiki it belongs to"} value={text} spellCheck={false} onChange={(event) => setText(event.target.value)} onKeyDown={onKey} />
      </div>
    </section>
  );
}
