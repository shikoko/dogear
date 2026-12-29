import type { Answer, Other, Plan } from "../planApi";

// A plan that everyone in a project answers for themselves. What's yours is where the answers of any other plan are, and
// `each` has the rest, as plan_each.rs gives it.

/** Whoever else tests it and still has steps left. */
export const othersLeft = ({ each }: Plan): Other[] => (each?.others ?? []).filter((it) => it.asked && it.left > 0);

/** The steps that you don't all agree on and that nobody chose an answer for. */
export const toChoose = ({ each }: Plan): string[] => (each?.apart ?? []).filter((key) => !each?.chosen[key]);

/** Somebody else answered something in it. */
export const hasOthersAnswers = ({ each }: Plan) => !!each?.others.some((it) => Object.keys(it.answers).length > 0);

/** The others said this in it, wherever. */
export const othersAnswers = ({ each }: Plan): Answer[] => (each?.others ?? []).flatMap((it) => Object.values(it.answers));

/** What the others said at a step. */
export const othersAt = ({ each }: Plan, key: string): Answer[] => (each?.others ?? []).flatMap((it) => it.answers[key] ?? []);

/** "has 2 steps left", or "hasn't started". */
export function howFarIs({ left, of }: Other): string {
  if (left === 0) return "is done";
  return left === of ? "hasn't started" : `has ${left === 1 ? "1 step" : `${left} steps`} left`;
}
