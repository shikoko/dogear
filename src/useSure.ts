import { useState } from "react";
import { useKeys } from "./useKeys";

/** One step's question, for a run. */
export interface Question {
  words: string;
  /** The steps that ask it. */
  steps: string[];
}

/** What a run changes that you could mind. It asks once, for all of its steps, and nothing starts before you say yes. */
export interface Asking {
  questions: Question[];
  answer: (yes: boolean) => void;
}

/** `press` is for the button that starts it, and `asking` is there while you haven't answered. */
export function useSure(questions: Question[], start: () => void): { press: () => void; asking: Asking | undefined } {
  /** What you were asked. If the plan says something else by now, you're asked again. */
  const [asked, setAsked] = useState("");
  const now = questions.map(({ words }) => words).join("\n");
  const isAsking = asked !== "" && asked === now;
  function answer(yes: boolean) {
    setAsked("");
    if (yes) start();
  }
  useKeys(isAsking ? { y: () => answer(true), n: () => answer(false) } : null);
  return { press: () => (now ? setAsked(now) : start()), asking: isAsking ? { questions, answer } : undefined };
}
