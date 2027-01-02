import type { Step } from "../planApi";

/** The app starts something over with it, like `bread reset`, so you're asked first. plan_sure.rs says the same. */
export const startsOver = (command: string) => command.split(/\s+/).some((word) => word.toLowerCase() === "reset");

function question(commands: string[]): string {
  const all = commands.map((command) => `\`${command.trim()}\``);
  return all.length === 1 ? `${all.join("")} resets something in the app. Is that fine?` : `${all.join(" and ")} reset something in the app. Is that fine?`;
}

/** What you say yes to before this command of the step goes to the app. Empty if it starts nothing over. */
export function sureOf(step: Step, command: string): string {
  if (!startsOver(command)) return "";
  const own = question([command]);
  const all = [...step.commands, ...step.parts.flatMap((part) => (part.what === "do" || part.what === "repeat" ? part.commands : []))];
  // The step's own question is about all of it, if nobody wrote one.
  return !step.sure || step.sure === question([...new Set(all.filter(startsOver))]) ? own : step.sure;
}
