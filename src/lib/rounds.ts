import type { Plan } from "../planApi";
import { isBeside, isFinished, isGoing, isTaken, isWaiting, left, roundKey, stepsOf, waitsForOthers } from "./plans";

/** The plans that are tested together, in their order. */
export interface Round {
  /** Tells it from the others. */
  key: string;
  name: string;
  plans: Plan[];
}

/** The round a plan is in, if it says so. `plans` are in the order to list them. */
export function roundOf(plan: Plan | undefined, plans: Plan[]): Round | undefined {
  if (!plan?.round) return undefined;
  return { key: roundKey(plan), name: plan.round, plans: plans.filter((it) => isBeside(it, plan)) };
}

/** The plans as they're listed: each round where its first plan is, and the ones without a round between them. */
export function inRounds(plans: Plan[]): (Plan | Round)[] {
  const seen = new Set<string>();
  return plans.flatMap((plan): (Plan | Round)[] => {
    const round = roundOf(plan, plans);
    if (!round) return [plan];
    if (seen.has(round.key)) return [];
    seen.add(round.key);
    return [round];
  });
}

/** What replaces a plan that's in the archive, as it's listed. If that's in the archive too, it's what replaces that. */
export function replacing(plan: Plan, plans: Plan[]): (Plan | Round)[] {
  const found = new Set<string>();
  const follow = ({ project, newer }: Plan) => {
    for (const it of plans.filter((it) => it.project === project && newer.includes(it.name) && !found.has(it.name))) {
      found.add(it.name);
      if (it.archived) follow(it);
    }
  };
  follow(plan);
  const inUse = plans.filter((it) => !it.archived && it.project === plan.project);
  return inRounds(inUse).filter((it) => (isRound(it) ? it.plans : [it]).some(({ name }) => found.has(name)));
}

export const isRound = (it: Plan | Round): it is Round => "plans" in it;

/** Nothing is left to do in it, whether or not Claude knows how it went. */
export const isDone = (plan: Plan) => !plan.unreadable && (plan.ended || isFinished(plan));

export const doneIn = (round: Round) => round.plans.filter(isDone).length;

/** How many of its steps have an answer, and how many there are. */
export function stepsIn({ plans }: Round): { done: number; all: number } {
  const all = plans.reduce((sum, plan) => sum + stepsOf(plan).length, 0);
  return { done: all - plans.reduce((sum, plan) => sum + left(plan), 0), all };
}

/** The plan to go on with: one you started, or the first that's left, or one with results that Claude doesn't have. In a
    shared project the others start some of them too. */
export function nextIn(round: Round): Plan | undefined {
  const plans = round.plans.filter((plan) => !isWaiting(plan) && !isTaken(plan) && !waitsForOthers(plan));
  const yours = plans.find((plan) => plan.held?.mine && !isDone(plan));
  return yours ?? plans.find((plan) => plan.begun && !isDone(plan)) ?? plans.find((plan) => !isDone(plan)) ?? plans.find(isGoing);
}

/** A light for each plan of a round. With more of them than `most`, a light is for a few plans after one another. */
export function lightsOf(round: Round, most: number): ("done" | "now" | "open")[] {
  const next = nextIn(round);
  const { plans } = round;
  const count = Math.min(most, plans.length);
  const start = (light: number) => Math.floor((light * plans.length) / count);
  return Array.from({ length: count }, (_, light) => {
    const its = plans.slice(start(light), start(light + 1));
    return its.every(isDone) ? "done" : next && its.includes(next) ? "now" : "open";
  });
}

/** "3 of 12 in The big build" */
export const placeIn = (round: Round, plan: Plan) => `${round.plans.indexOf(plan) + 1} of ${round.plans.length} in ${round.name}`;
