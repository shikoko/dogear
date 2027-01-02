import { useState } from "react";
import type { Listed } from "./api";
import { BeforeAfter } from "./BeforeAfter";
import { FirstThere } from "./FirstThere";
import { HideDrawing } from "./HideDrawing";
import { address, addresses } from "./lib/address";
import { PlaySign } from "./PlaySign";
import type { Shot } from "./useShot";

/** The big picture, the clip, or a moment of it. */
export function Pictures({ listed, shot: { playing, frame, onPlay, onFrame } }: { listed: Listed; shot: Shot }) {
  const { picture, markedPicture, clip, frames, fixPicture, fixVideo } = listed.note;
  const [broken, setBroken] = useState(false);
  const [clean, setClean] = useState(false);
  const large = frames.includes(frame);
  const fixed = !!fixPicture || !!fixVideo;
  const stills = addresses(listed, large ? [frame] : [clean ? "" : markedPicture, picture, frames.at(-1)]);

  if (stills.length === 0 && !clip && !fixed) return null;
  if (fixed && !large) return <BeforeAfter listed={listed} />;
  return (
    <div className="shot">
      {playing && clip && <video src={address(listed, clip)} autoPlay controls loop onError={() => setBroken(true)} />}
      {!playing && <FirstThere from={stills} alt="The window when you made this note" decoding="async" />}
      {fixed && (
        <button type="button" className="both" onClick={() => onFrame("")}>
          Before and after
        </button>
      )}
      {clip && !playing && !fixed && <PlaySign label="Play the video" onPlay={onPlay} />}
      {markedPicture && !large && !playing && <HideDrawing hidden={clean} onHide={setClean} />}
      {broken && playing && (
        <p role="alert">The video can&apos;t be played here. It&apos;s clip.mp4 in the note&apos;s folder.</p>
      )}
    </div>
  );
}
