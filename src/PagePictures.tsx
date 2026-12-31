import { useState } from "react";
import { pictureOf } from "./lib/wikiPictures";
import type { Page } from "./wikiApi";
import "./styles/open-note.css";

/** The first one is large. The others are small under it, and a click makes one large. */
export function PagePictures({ page }: { page: Page }) {
  const [on, setOn] = useState(0);
  const [failed, setFailed] = useState<string[]>([]);
  const pictures = page.pictures.filter((it) => !failed.includes(it.file));
  const large = pictures[on] ?? pictures[0];
  if (!large) return null;
  const gone = (file: string) => setFailed((before) => [...before, file]);
  return (
    <>
      <figure className="shot">
        <img src={pictureOf(page, large.file)} alt={large.words || page.title} decoding="async" onError={() => gone(large.file)} />
        {large.words && <figcaption>{large.words}</figcaption>}
      </figure>
      {pictures.length > 1 && (
        <div className="frames">
          {pictures.map((it) => (
            <button type="button" key={it.file} aria-label={it.words || "Another picture"} aria-pressed={it === large} onClick={() => setOn(pictures.indexOf(it))}>
              <img src={pictureOf(page, it.file)} alt="" decoding="async" onError={() => gone(it.file)} />
            </button>
          ))}
        </div>
      )}
    </>
  );
}
