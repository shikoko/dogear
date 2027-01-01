// The words that a project's test cases are labelled with, to choose from.
import type { Case } from "../caseApi";
import { plain } from "./labels";

export type CaseWord = "type" | "part" | "about";
export type CaseWords = Record<CaseWord, string[]>;

/** Each once, the most common first. */
function common(all: string[]): string[] {
  const found = new Map<string, { words: string; count: number }>();
  for (const words of all.filter(Boolean)) {
    const one = found.get(plain(words)) ?? { words, count: 0 };
    found.set(plain(words), { ...one, count: one.count + 1 });
  }
  return [...found.values()].sort((a, b) => b.count - a.count || a.words.localeCompare(b.words)).map((it) => it.words);
}

/** `parts` are the ones its notes have, as a part of the app is the same for both. */
export const wordsOf = (cases: Case[], parts: string[]): CaseWords => ({
  type: common(cases.map((it) => it.type)),
  part: common([...parts, ...cases.map((it) => it.part)]),
  about: common(cases.map((it) => it.about)),
});
