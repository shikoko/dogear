// The test plans about a page of the wiki, and how they went.
import type { Listed } from "../api";
import type { Plan, Step } from "../planApi";
import type { Page } from "../wikiApi";
import { left, stateOf, stepsOf, titleOf, whyWrong } from "./plans";

/** The steps of a plan that are about the page: all of them, if the plan is. */
const about = (plan: Plan, page: Page): Step[] => stepsOf(plan).filter((step) => (step.page || plan.page) === page.name);

/** The newest first. */
export const plansOf = (page: Page, plans: Plan[]): Plan[] =>
  plans.filter((it) => it.project === page.project && about(it, page).length > 0).sort((a, b) => b.at.localeCompare(a.at));

export interface Went {
  /** In a few words, with the version. */
  says: string;
  state: "open" | "done" | "wrong";
  wrong: { key: string; step: string; why: string }[];
}

/** How the steps about the page went. */
export function howItWent(plan: Plan, page: Page, notes: Listed[]): Went {
  const steps = about(plan, page).filter((step) => step.kind === "step");
  const [bad, open] = [steps.filter((step) => stateOf(plan, step) === "wrong"), steps.filter((step) => stateOf(plan, step) === "open").length];
  const wrong = bad.map((step) => ({
    key: step.key,
    step: titleOf(step),
    why: plan.answers[step.key]?.text || whyWrong(plan, step, notes).map((it) => it.note.text).join(" "),
  }));
  const isOver = plan.ended || left(plan) === 0;
  const count = `${bad.length} of ${steps.length} wrong`;
  const went =
    open === steps.length ? "Not tested yet" : bad.length > 0 ? (isOver || open === 0 ? count : `${count} so far`) : open > 0 ? `${steps.length - open} of ${steps.length} fine so far` : "Everything was fine";
  return { says: [plan.version, went].filter(Boolean).join(", "), state: bad.length > 0 ? "wrong" : open > 0 ? "open" : "done", wrong };
}
