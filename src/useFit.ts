import { type RefObject, useLayoutEffect } from "react";
import * as api from "./api";
import { heightFor } from "./lib/fit";

/** How tall the line is that says how to get the keys back (NoKeys.tsx), with the gap under it. In pixels. */
const NO_KEYS = 26;

/** How tall the box has to be to show all of its step. Null without a step. There's always room for the line about the
 *  keys, so that the box doesn't change when you click in the app. */
function needsOf(box: HTMLElement): number | null {
  const what = box.querySelector<HTMLElement>(".what");
  const words = what?.firstElementChild;
  if (!what || !(words instanceof HTMLElement)) return null;
  // Without the scrollbar, which takes some of the width.
  what.style.overflow = "hidden";
  const line = box.querySelector(".no-keys") ? 0 : NO_KEYS;
  const needs = box.clientHeight - what.clientHeight + words.offsetHeight + line;
  what.style.overflow = "";
  return needs;
}

/**
 * Makes the small box as tall as the step in it, and gives a note the usual size back. Its window is as tall as the box can
 * get, and see-through above it, so nothing has to wait for a window that changes. The app is told how tall the box is, as a
 * click above it is for what's behind. `showing` is what's in the box, and null while it isn't the small box.
 */
export function useFit(box: RefObject<HTMLElement | null>, showing: { number: number } | null) {
  const number = showing?.number;

  useLayoutEffect(() => {
    const note = box.current;
    if (!note || number === undefined) return;
    let told = 0;

    function fit() {
      if (!note) return;
      const height = heightFor(needsOf(note), window.innerHeight);
      note.style.height = `${height}px`;
      if (height === told) return;
      told = height;
      // If the window can't, the box can still be read, and all of its keys work.
      void api.fitNote(height).catch(() => {});
    }

    // It also tells once at the start, before the first time that this is drawn.
    const watching = new ResizeObserver(fit);
    watching.observe(note);
    for (const part of note.querySelectorAll(".what, .what > :first-child")) watching.observe(part);
    // The words can need more room in the same place, once their font is there.
    window.addEventListener("resize", fit);
    fit();
    return () => {
      watching.disconnect();
      window.removeEventListener("resize", fit);
      note.style.height = "";
    };
  }, [box, number, showing]);
}
