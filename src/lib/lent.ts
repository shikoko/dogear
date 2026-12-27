import type { Listed } from "../api";
import type { Plan } from "../planApi";

/** A number for a text, the same each time, and far from the one for a text that's nearly the same. */
function numberOf(text: string): number {
  let number = 0x811c9dc5;
  for (let at = 0; at < text.length; at++) number = Math.imul(number ^ text.charCodeAt(at), 0x01000193);
  number = Math.imul(number ^ (number >>> 16), 0x45d9f3b);
  return (number ^ (number >>> 16)) >>> 0;
}

/**
 * The note whose picture stands on the plan's first page when no step has one. Each of the project's plans gets another
 * one, as long as there are enough, and mostly keeps it when notes come and go.
 */
export function lentTo(plan: Plan, others: Plan[], notes: Listed[]): Listed | undefined {
  const all = notes.filter((it) => it.project === plan.project && !it.unreadable && it.note.picture);
  let free = all;
  for (const { name } of [plan, ...others].sort((a, b) => (a.name < b.name ? -1 : 1))) {
    if (free.length === 0) free = all;
    const fit = (it: Listed) => numberOf(`${name}/${it.id}`);
    const best = free.reduce<Listed | undefined>((best, it) => (best && fit(best) >= fit(it) ? best : it), undefined);
    if (name === plan.name) return best;
    free = free.filter((it) => it !== best);
  }
  return undefined;
}
