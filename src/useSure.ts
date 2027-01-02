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

/** `press` is for the button that starts it, and `asking` is there while you haven't answered. Once it starts, the app first
 *  puts your story aside, and until it has, `isStarting`. */
export function useSure(questions: Question[], start: () => Promise<void>): { press: () => void; asking: Asking | undefined; isStarting: boolean } {
  /** What you were asked. If the plan says something else by now, you're asked again. */
  const [asked, setAsked] = useState("");
  const [isStarting, setStarting] = useState(false);
  const now = questions.map(({ words }) => words).join("\n");
  const isAsking = asked !== "" && asked === now;
  function begin() {
    if (isStarting) return;
    setStarting(true);
    void start().finally(() => setStarting(false));
  }
  function answer(yes: boolean) {
    setAsked("");
    if (yes) begin();
  }
  useKeys(isAsking ? { y: () => answer(true), n: () => answer(false) } : null);
  return { press: () => (now ? setAsked(now) : begin()), asking: isAsking ? { questions, answer } : undefined, isStarting };
}
