import type { ReactNode } from "react";
import * as api from "./api";
import { BinIcon, FolderIcon } from "./icons";
import { More } from "./More";

interface Props {
  listed: api.Listed;
  change: (asked: Promise<void>) => Promise<boolean>;
  onDelete: () => void;
  children?: ReactNode;
}

/** What else you can do with a note. */
export const NoteMore = ({ listed, change, onDelete, children }: Props) => (
  <More up>
    {children}
    <button type="button" onClick={() => void change(api.openNoteFolder(listed))}>
      <FolderIcon /> Open its folder
    </button>
    <button type="button" onClick={onDelete}>
      <BinIcon /> Move to the Recycle Bin
    </button>
  </More>
);
