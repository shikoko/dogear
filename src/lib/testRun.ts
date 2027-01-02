// What a test run does by itself at each step, and what's left for your hands. The same as in test_run_steps.rs.
import { convertFileSrc } from "@tauri-apps/api/core";
import type { Running } from "../api";
import type { Part, Plan, Section, Step } from "../planApi";
import type { RanStep, TestRun } from "../testRunApi";
import { runsIn } from "./inApp";
import { inFolder } from "./notes";
import type { Numbered } from "./numbers";
import { linesOf } from "./plans";
import { wayTo } from "./there";
import { neededIn } from "./ways";

/** What a run gives to the app at a step, in its order. */
export interface ToDo {
  command: string;
  place: boolean;
  should?: string;
}

const KINDS: Part["what"][] = ["do", "there", "check"];

export function toDoAt(step: Step): ToDo[] {
  const own = step.commands.map((command) => ({ command, place: false }));
  const parts = step.parts.filter((part) => KINDS.includes(part.what));
  return [...own, ...parts.flatMap(({ what, text, commands }) => commands.map((command) => ({ command, place: what === "there", ...(what === "check" && { should: text }) })))];
}

/** The commands for the app at a step, each once. */
export const commandsAt = (step: Step) => [...new Set(toDoAt(step).filter((it) => !it.place).map(({ command }) => command))];

/** The app runs, and does things for Dogear. Until then nobody knows which. */
export const isOpen = (project: string, apps: Running[]) => apps.some((app) => app.project === project && (!!app.takesYouThere || (app.runsCommands ?? []).length > 0));

/** What the app does by itself. All of it until it's open. run_alone.rs says the same. */
export const doesIn =
  (project: string, apps: Running[]) =>
  ({ command, place }: ToDo): boolean =>
    !isOpen(project, apps) || (place ? wayTo(project, command, null, apps).goes : runsIn(project, command, apps));

export type Does = ReturnType<typeof doesIn>;

/** What Dogear does at a step, and the commands that the app doesn't run for it. */
export function partedAt(step: Step, does: Does) {
  return { does: toDoAt(step).filter(does), left: commandsAt(step).filter((command) => !does({ command, place: false })) };
}

const gives = ({ what, commands }: Part): ToDo[] => (KINDS.includes(what) ? commands.map((command) => ({ command, place: what === "there" })) : []);
/** These only show something, or Dogear waits for them. */
const NOTHING_TO_DO: Part["what"][] = ["wait", "see", "picture", "files"];

/** Dogear does nothing of this line of a step. "Go to the baker" with a place under it is something it does. */
export const isYours = (line: [Part, ...Part[]], does: Does): boolean => !NOTHING_TO_DO.includes(line[0].what) && !line.flatMap(gives).some(does);

const WORDS: Partial<Record<Part["what"], string>> = { there: "Go there", commit: "Commit", message: "Write the message" };

/** What the step asks of you that the run doesn't do. */
export function byHand(step: Step, does: Does): string[] {
  const code = (commands: string[]) => commands.map((command) => `\`${command}\``).join(", ");
  const own = code(step.commands.filter((command) => !does({ command, place: false })));
  const inWords = (line: [Part, ...Part[]]) => {
    const [{ what, text, menu }] = line;
    // Nobody reads the command of a place.
    const left = line.flatMap((part) => (part.what === "run" ? part.commands : gives(part).filter((it) => !it.place && !does(it)).map(({ command }) => command)));
    if (!isYours(line, does)) return code(left);
    const words = menu.join(" > ") || (what === "do" && text) || WORDS[what];
    return words && left.length > 0 ? `${words} (${code(left)})` : words || code(left);
  };
  return [own, ...linesOf(step).map(inWords)].filter(Boolean);
}

export const ranAt = (run: TestRun | undefined, step: Step): RanStep | undefined => run?.steps.find((it) => it.step === step.key);

/** The steps of a section, each once: one can check several notes. */
export const onceIn = (plan: Plan, section: Section) => neededIn(plan, section).filter((step) => step.turn <= 1);

const everyOne = (plan: Plan) => plan.sections.flatMap((section) => onceIn(plan, section));

/** The steps that Dogear does all of, the ones it does a part of, and the ones that are only for you. */
export function partedIn(plan: Plan, does: Does) {
  const steps = everyOne(plan);
  const runs = steps.filter((step) => partedAt(step, does).does.length > 0);
  return { runs, whole: runs.filter((step) => byHand(step, does).length === 0), half: runs.filter((step) => byHand(step, does).length > 0), yours: steps.filter((step) => !runs.includes(step)) };
}

/** Every command and place that it does there, in order. */
export const allOf = (steps: Step[], does: Does) => steps.flatMap((step) => partedAt(step, does).does.map(({ command }) => command));

/** There's something in it that Dogear can do by itself. */
export const canRun = (plan: Plan) => everyOne(plan).some((step) => toDoAt(step).length > 0);

/** The steps that the run does or did, the ones that it left to you, and the ones that Dogear can do and that you didn't choose. */
export function ofRun(plan: Plan, run: TestRun) {
  const steps = everyOne(plan);
  const does = (step: Step) => (run.of ? run.of.includes(step.key) : toDoAt(step).length > 0);
  const shown = steps.filter((step) => does(step) || ranAt(run, step));
  const rest = steps.filter((step) => !shown.includes(step));
  return { does: steps.filter(does), shown, later: run.part ? rest.filter((step) => toDoAt(step).length > 0) : [], yours: run.part ? [] : rest };
}

export const isGoing = (run: TestRun | undefined) => !!run && !run.ended;

export const wrongIn = (ran: RanStep) => ran.commands.filter((it) => it.right === false || !!it.refused);

/** Where the page can load a file of the run from. */
export const fileOf = (run: TestRun, file: string) => convertFileSrc(inFolder(run, file));

/** A step's numbers, with what came of each in the run. What you've checked yourself counts before that. */
export function withRun(all: Numbered[], ran: RanStep | undefined): Numbered[] {
  const left = [...(ran?.commands ?? [])];
  return all.map((it) => {
    const index = it.picture ? -1 : left.findIndex(({ command }) => command === it.text);
    const [one] = index < 0 ? [] : left.splice(index, 1);
    if (!one) return it;
    const { command, said = "", should = "", right } = one;
    return { ...it, ran: one, ...(it.check && right !== undefined && { check: { ...it.check, kept: it.check.kept ?? { command, said, should, right } } }) };
  });
}
