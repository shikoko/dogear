import type { Listed } from "./api";
import { Seers } from "./By";
import { partOf } from "./lib/labels";
import { when } from "./lib/notes";
import { ShortTags } from "./Tags";
import { Thumbnail } from "./Thumbnail";
import { useNameOf } from "./useNameOf";

interface Props {
  listed: Listed;
  /** They're from more than one project, so each says which. */
  mixed: boolean;
  onOpen: () => void;
}

/** A note in the list, over the whole width. */
export function NoteRow({ listed, mixed, onOpen }: Props) {
  const nameOf = useNameOf();
  const { note } = listed;
  return (
    <li>
      <button type="button" className="note-row" onClick={onOpen}>
        <Thumbnail listed={listed} />
        <span className="said-and-who">
          <strong>{listed.unreadable ? listed.id : note.text}</strong>
          <small>
            <Seers listed={listed} />
            {mixed && <span>{nameOf(listed.project)}</span>}
          </small>
        </span>
        <span className="its-tags">
          <ShortTags note={note} />
        </span>
        <span className="its-part">{partOf(note)}</span>
        <time>{when(note.at)}</time>
      </button>
    </li>
  );
}
