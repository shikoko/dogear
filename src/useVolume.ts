import { useState } from "react";

/** Where the browser keeps it, so that the next film is as loud. */
const KEPT = { volume: "volume", muted: "muted" };
/** Closer to nothing than this is nothing. */
const LEAST = 0.03;

function kept(): number {
  const volume = Number(localStorage.getItem(KEPT.volume) ?? 1);
  return volume >= LEAST && volume <= 1 ? volume : 1;
}

/** How loud films are, from 0 to 1. With the sound off it still knows how loud it was, for when it's on again. */
export function useVolume() {
  const [volume, setVolume] = useState(kept);
  const [muted, setMuted] = useState(() => localStorage.getItem(KEPT.muted) === "yes");

  function mute(is: boolean) {
    setMuted(is);
    localStorage.setItem(KEPT.muted, is ? "yes" : "no");
  }

  return {
    heard: muted ? 0 : volume,
    toggle: () => mute(!muted),
    set: (wanted: number) => {
      mute(wanted < LEAST);
      if (wanted < LEAST) return;
      const volume = Math.min(1, wanted);
      setVolume(volume);
      localStorage.setItem(KEPT.volume, volume.toFixed(2));
    },
  };
}
