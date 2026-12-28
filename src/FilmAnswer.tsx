import { BinIcon, FolderIcon } from "./icons";
import type { Film, FilmVersion } from "./filmApi";
import { Verdict } from "./Verdict";

interface Props {
  version: FilmVersion;
  next: Film | undefined;
  onRight: (right: boolean) => void;
  onWrong: () => void;
  onNext: () => void;
  onFolder: () => void;
  onDelete: () => void;
}

/** What you can say about a film. */
export function FilmAnswer({ version, next, onRight, onWrong, onNext, onFolder, onDelete }: Props) {
  const right = !!version.rightAt;
  return (
    <div className="actions">
      <Verdict
        keys
        first="Enter"
        words={["Looks right", "Wrong here"]}
        answer={right ? "fixed" : undefined}
        onFixed={() => !right && onRight(true)}
        onWrong={onWrong}
      />
      {right && (
        <div className="done">
          <span role="status">You said it looks right.</span>
          <button type="button" title="Ctrl+Z" onClick={() => onRight(false)}>
            Undo
          </button>
        </div>
      )}
      <span className="tail">
        {right && next && (
          <button type="button" className="pixel accent" aria-label="Next film" title={next.title} onClick={onNext}>
            <span className="caps">
              Next<span className="film-word"> film</span>
            </span>{" "}
            <kbd aria-hidden="true">Enter</kbd>
          </button>
        )}
        <button type="button" title="Open its folder" aria-label="Open its folder" onClick={onFolder}>
          <FolderIcon />
        </button>
        <button type="button" title="Move to the Recycle Bin" aria-label="Move to the Recycle Bin" onClick={onDelete}>
          <BinIcon />
        </button>
      </span>
    </div>
  );
}
