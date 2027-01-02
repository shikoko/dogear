// What you paste to Claude to ask about a test plan, a test case or one of their steps: which one it is, and the tool that
// gives it. Your question goes after it. Copying it says nothing about how anything went, so nothing counts as told.
import type { Case } from "../caseApi";
import type { Plan, Step } from "../planApi";
import { nameOf, wordsOf } from "./plans";

/** `place` is what its page says: "Step 3 of 12, The square". */
export function aboutStep(plan: Plan, step: Step, place: string): string {
  const byWords = step.key === plainly(step.text);
  const named = byWords ? `plan \`${plan.name}\`, and the words above as \`step\`` : `plan \`${plan.name}\` and step \`${step.key}\``;
  return asks(
    `this step of a test plan in Dogear:\n\n"${byWords ? step.text : wordsOf(step)}"\n${[place, `in ${called(plan)}`].filter(Boolean).join(", ")}`,
    `\`read_results\` gives you the step and how it went, with project \`${plan.project}\`, ${named}. On my PC the plan is in ${plan.file}`,
  );
}

export const aboutPlan = (plan: Plan): string =>
  asks(
    `the test plan ${called(plan)} in Dogear.`,
    `\`read_results\` gives you the plan and how it went, with project \`${plan.project}\` and plan \`${plan.name}\`. On my PC it's in ${plan.file}`,
  );

export const aboutCase = (it: Case): string => asks(`the test case "${it.title}" in Dogear.`, gives(it));

/** `number` is the step's place in it, from 1. */
export const aboutCaseStep = (it: Case, step: Step, number: number): string =>
  asks(`this step of a test case in Dogear:\n\n"${wordsOf(step)}"\nStep ${number} of ${it.steps.length}, in "${it.title}"`, gives(it));

const gives = ({ project, name }: Case) => `\`read_case\` gives you all of it, with project \`${project}\` and case \`${name}\`.`;

/** The empty line at its end is where you type. */
const asks = (what: string, how: string) => `I have a question about ${what}\n\n${how}\n\n`;

const called = (plan: Plan) => `"${nameOf(plan)}"${plan.version && ` for ${plan.version}`}`;

/** As plan_keys.rs makes a key of a step's words. */
const plainly = (words: string) => words.split(/\s+/).filter(Boolean).join(" ").toLowerCase();
