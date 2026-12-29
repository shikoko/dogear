import type { Listed } from "../api";
import type { Held, Plan } from "../planApi";
import { ago, when } from "./notes";
import { isTaken, left, stepsOf } from "./plans";
import { eachOf } from "./shared";

/** After an hour without an answer they've probably left it. In milliseconds. */
const RECENT = 60 * 60_000;

const at = (time: number) => new Date(time).toISOString();

/** "Since 4:05 PM", or "Since yesterday". */
function since(held: Held): string {
  const said = when(at(held.since));
  return `Since ${said === "Yesterday" ? "yesterday" : said}`;
}

/** When they were there last, or nothing if they've only just started. */
const lastAnswer = (held: Held) => (held.last > held.since ? `The last answer was ${ago(at(held.last))}` : "");

export const sinceWhen = (held: Held) => [since(held), lastAnswer(held)].filter(Boolean).map((it) => `${it}.`).join(" ");

/** The same for the small box: "Since 4:05 PM, 2 of 5 steps done." */
export function howFar(plan: Plan, held: Held): string {
  const all = stepsOf(plan).length;
  return `${since(held)}, ${all - left(plan)} of ${all} steps done.`;
}

/** What happens if you take it over. */
export function ifTakenOver(plan: Plan, held: Held): string {
  const done = stepsOf(plan).length - left(plan);
  const recent = Date.now() - held.last < RECENT ? ", so they may still be testing" : "";
  const still = `${lastAnswer(held) || `They started it ${ago(at(held.since))}`}${recent}.`;
  const answers = done === 0 ? "" : done === 1 ? "Their answer stays in the plan. " : `Their ${done} answers stay in the plan. `;
  return `${still} ${answers}They see that you took over.`;
}

/** The plan that somebody else is testing this note in. What you'd say about it would be an answer in their plan. */
export const testedIn = (plans: Plan[], { project, id }: Listed) =>
  plans.find((plan) => plan.project === project && isTaken(plan) && eachOf(plan).some((step) => step.note === id));

/** What it says where the next plan would be. The others can be on the rest. */
export const nothingElse = (others: Plan[], otherwise: string) =>
  others.some(isTaken) ? "Somebody else is on every plan that's left." : otherwise;
