// Which picture of a step goes with which of its numbers in the small box.
import type { After, Picture, Step } from "../planApi";
import type { Numbered } from "./numbers";
import { capital, linesOf, numberedIn, titleOf } from "./plans";

/** What each number of a step is for, in the plan's own words, from 1. Empty for a command that says nothing about itself. */
export function wordsAt(step: Step): string[] {
  const inLines = linesOf(step).flatMap((line) => {
    const [{ what, text }] = line;
    const words = what === "do" || what === "picture" ? text : "";
    // What a place's command says is never shown.
    return line.flatMap((part) => numberedIn(part).map(() => capital(words || (["there", "picture"].includes(part.what) ? titleOf(step) : ""))));
  });
  return [...step.commands.map(() => ""), ...inLines];
}

/** What to keep with a picture that's taken after this number, or at first for 0. */
export function afterOf(step: Step, all: Numbered[], key: number): After {
  if (key === 0) return { number: 0, did: "", words: all.length > 0 ? "At the start" : "" };
  return { number: key, did: all[key - 1]?.text ?? "", words: wordsAt(step)[key - 1] ?? "" };
}

/** The pictures of each number, and at 0 the ones from before you did anything. If the step has changed since, a picture
 *  goes where the same is said now. */
export function shotsAt(step: Step, all: Numbered[], pictures: Picture[]): Picture[][] {
  const words = wordsAt(step);
  const at: Picture[][] = [...all, null].map(() => []);
  for (const picture of pictures) {
    const is = (index: number) => all[index]?.text === (picture.did ?? "") && words[index] === (picture.words ?? "");
    const found = is(picture.after - 1) ? picture.after : all.findIndex((_, index) => is(index)) + 1;
    at[picture.after === 0 ? 0 : found]?.push(picture);
  }
  return at;
}

/** What the next picture is for: the one that the plan asks for after what you did last, or else one more of that. */
export function toTake(all: Numbered[], last: number, shots: Picture[][]): number {
  for (let key = last + 1; all[key - 1]?.picture; key++) if (shots[key]?.length === 0) return key;
  return last;
}
