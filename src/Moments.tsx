import type { Listed } from "./api";
import { address } from "./lib/address";
import { secondsFrom } from "./lib/notes";
import type { Shot } from "./useShot";

/** When a frame was showing, counted from the shortcut. */
function timeOf(seconds: number | null): string {
  if (seconds === null) return "";
  return `${seconds > 0 ? "+" : ""}${seconds}s`;
}

function described(seconds: number | null): string {
  if (seconds === null) return "A moment from the video";
  return `${Math.abs(seconds)} seconds ${seconds > 0 ? "after" : "before"}`;
}

/** Moments of the video, to see one large. */
export function Moments({ listed, shot: { playing, frame, onFrame } }: { listed: Listed; shot: Shot }) {
  const { frames } = listed.note;
  if (frames.length < 2) return null;
  return (
    <div className="frames">
      {frames.map((file) => (
        <button
          type="button"
          key={file}
          aria-label={described(secondsFrom(file))}
          aria-pressed={!playing && file === frame}
          // Choosing it again goes back to the full-size picture.
          onClick={() => onFrame(file === frame && !playing ? "" : file)}
        >
          <img src={address(listed, file)} alt="" decoding="async" />
          <small className={secondsFrom(file) === 0 ? "now" : undefined}>{timeOf(secondsFrom(file))}</small>
        </button>
      ))}
    </div>
  );
}
