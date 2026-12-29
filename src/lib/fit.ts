/** How tall the small box is for a note. It's never lower than this (BOX in windows.rs). */
export const LEAST = 212;

/** How tall the small box is for a step that needs this much, or for a note. Its window is as tall as it can get. */
export const heightFor = (needs: number | null, most: number): number => Math.ceil(Math.max(LEAST, Math.min(needs ?? LEAST, most)));
