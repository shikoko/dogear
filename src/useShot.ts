import { useState } from "react";

/** What the big picture of a note shows: the picture, the video, or a moment of it. */
export interface Shot {
  playing: boolean;
  /** The moment's file. Empty for the picture itself. */
  frame: string;
  onPlay: () => void;
  onFrame: (frame: string) => void;
}

export function useShot(): Shot {
  const [playing, setPlaying] = useState(false);
  const [frame, setFrame] = useState("");
  return {
    playing,
    frame,
    onPlay: () => setPlaying(true),
    onFrame: (to) => {
      setPlaying(false);
      setFrame(to);
    },
  };
}
