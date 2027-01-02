import type { JustSaid } from "./Phone";

export interface Undo {
  said: JustSaid;
  onUndo: () => void;
}

/** What you said about the note before, and a way back. */
export const Said = ({ said: { listed, isWrong }, onUndo }: Undo) => (
  <div className="done">
    <span role="status">
      {isWrong ? "Back with Claude: " : "Fixed: "}
      <b>{listed.note.text}</b>
    </span>
    <button type="button" onClick={onUndo}>
      Undo
    </button>
  </div>
);
