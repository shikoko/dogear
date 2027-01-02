// What the windows ask the app about test plans. The shapes match plan.rs, plan_parts.rs, plan_before.rs, plan_compare.rs, plans.rs, who.rs and plan_page.rs.
import { invoke } from "@tauri-apps/api/core";
import type { TestRun } from "./testRunApi";

/** Something that has to be so before a command runs. Dogear only looks at it. */
export interface Need {
  kind: "closed" | "branch" | "commit";
  /** The branch, the start of the commit, or what the program is called. */
  name: string;
  /** The program's file name. */
  program: string;
}

/** One of the things a step takes, in the order they happen. */
export interface Part {
  /** `run` is a command that Dogear can run, and `there` one that takes you to a place, which is only a button. `picture` is one to take. `commit` is the branch to commit on, `files` what goes in, and `message` its message. `needs` is what has to be so before the commands after it run. `check` is a command for the app, and its text the answer that it should give. The answer to `write` is only written down, `until` has to say yes before anything goes on, and `repeat` is done several times. */
  what: "do" | "run" | "needs" | "there" | "picture" | "menu" | "wait" | "see" | "check" | "write" | "until" | "repeat" | "commit" | "files" | "message";
  /** Empty for a menu, a command to run, a place, a branch, a message, and a picture that says nothing more. Commands in the middle of a sentence are between backticks. */
  text: string;
  /** The way through a menu, from the first one to what to choose. */
  menu: string[];
  /** What to copy for this part, or the one command to run. */
  commands: string[];
  /** The branch to commit on isn't there yet. */
  new: boolean;
  /** Only for `needs`. Null if Dogear can't look at it, and then there's only its text. */
  need: Need | null;
  /** How many times, for `repeat`. */
  times?: number;
  /** How long it can take, for `until`. */
  seconds?: number;
}

/** What the app said to a `check`, and whether it's what it should say. For a `write` it should say nothing in particular. */
export interface Checked {
  command: string;
  should: string;
  said: string;
  right: boolean;
}

export interface Step {
  key: string;
  /** Other keys it had before. A note says the one from when it was made. */
  was: string[];
  kind: "step" | "stop" | "ask";
  /** Commands in the middle of a sentence are between backticks. */
  text: string;
  /** What to call it, if parts of it were found in its words. */
  title: string;
  /** What there is to copy, in order, that isn't in one of its parts. */
  commands: string[];
  parts: Part[];
  /** The id of the note it checks. */
  note: string;
  /** A step that checks several notes is one step for each: which of them this is, from 1, and how many there are.
   *  lib/shared.ts puts them together. */
  turn: number;
  of: number;
  /** Why it has to be tested again. */
  again: string;
  /** A question about how it went, which Yes or No answers. */
  asks: string;
  /** What a test run asks before it starts, as the step changes something that you could mind. */
  sure?: string;
  /** It changes git for everyone, so it's only for whoever does git. */
  git: boolean;
  /** It's only for one answer to another step's question. */
  only: { step: string; yes: boolean } | null;
  /** The name of the page of the wiki that it's about. */
  page?: string;
}

export interface Section {
  name: string;
  /** Sentences that aren't steps. */
  about: string;
  steps: Step[];
}

export interface Answer {
  verdict: "done" | "wrong" | "skipped";
  /** "Yes" or "No" for a step that asks. */
  text?: string;
  /** It was in results you copied. */
  told?: boolean;
  /** The version the plan was for then. */
  version?: string;
  /** Who said it, by their number in a shared project, and when. */
  by?: number;
  at?: string;
  /** What was said the times before, the oldest first. */
  before?: Answer[];
}

/** Who is on a plan of a shared project. The times are in milliseconds. */
export interface Held {
  number: number;
  name: string;
  /** It's you. */
  mine: boolean;
  since: number;
  /** When their last answer came. */
  last: number;
  /** They took it over from you, and you haven't started another since. */
  lost: boolean;
}

/** Who tests a plan. One for somebody is only marked as theirs, and one for everyone doesn't lock. */
export type Testers = { who: "anyone" } | { who: "everyone" } | { who: "one"; number: number; name: string };

/** Somebody else who answers a plan for everyone. */
export interface Other {
  number: number;
  name: string;
  answers: Record<string, Answer>;
  /** How many steps they still have to do, and of how many. */
  left: number;
  of: number;
  /** The plan isn't finished without them. */
  asked: boolean;
}

/** What only a plan for everyone has. lib/each.ts has what follows from it. */
export interface Each {
  others: Other[];
  /** The plan isn't finished without you, as you were there when it began. */
  asked: boolean;
  /** The keys of the steps that you don't agree on. */
  apart: string[];
  /** Whose answer counts there, where somebody chose. */
  chosen: Record<string, { person: number; by: number; at: string }>;
}

/** A picture you added to a step. */
export interface Picture {
  name: string;
  file: string;
  /** The same one, smaller. */
  small: string;
  /** The number of what it was taken after, in the small box. 0 if you did nothing yet. */
  after: number;
  /** If that's a command or a place, what it was. */
  did?: string;
  /** What it's of, in the plan's words. */
  words?: string;
  /** Who took it, by their number in a shared project. */
  by?: number;
}

/** What you did last before a picture: `after`, `did` and `words` of the picture it gives. */
export interface After {
  number: number;
  did: string;
  words: string;
}

export interface Plan {
  project: string;
  name: string;
  file: string;
  /** When it was written. */
  at: string;
  title: string;
  branch: string;
  version: string;
  /** Why it can't be tested yet, in the agent's words. Empty if it can. */
  notReady: string;
  /** The round of testing it belongs to, or empty. */
  round: string;
  /** The name of the page of the wiki that it's about. */
  page?: string;
  /** The names of the plans that replace it. */
  newer: string[];
  /** Its place in its round, or which part its title says it is. */
  part: { number: number; of: number | null } | null;
  sections: Section[];
  /** The key of the step you're on. Empty after the last one. */
  on: string;
  /** By the steps' keys. */
  answers: Record<string, Answer>;
  /** What you said last time about steps that have to be tested again. */
  before: Record<string, Answer>;
  /** The pictures you added, by the steps' keys, the first one first. */
  pictures: Record<string, Picture[]>;
  /** What the app said at each step that checks something, by the steps' keys. Not there if it said nothing. */
  checked?: Record<string, Checked[]>;
  /** How Dogear went through it by itself, the last time. */
  run?: TestRun;
  /** The ids of the notes you made at each step while you were testing it, the oldest first. */
  noted: Record<string, string[]>;
  /** You've been past its first page, for this version of the app. */
  begun: boolean;
  /** You ended it yourself, and there's nothing new to test in it since. */
  ended: boolean;
  /** Newer ones replace it, and you didn't put it back. */
  archived: boolean;
  unreadable: string;
  /** Others test in its project too. */
  shared: boolean;
  /** Whoever does git in its project. Nobody if you do it yourself. */
  forGit: { number: number; name: string }[];
  held: Held | null;
  testers: Testers;
  /** Null unless everyone tests it. */
  each: Each | null;
}

export interface Results {
  text: string;
  /** The new notes in it, which are Claude's once it has this. */
  notes: string[];
}

type Which = Pick<Plan, "project" | "name">;
const which = ({ project, name }: Which) => ({ project, name });

/** Every plan, the newest first. The plans of a round are together, in its order, and so are a project's others with a number. */
export const plans = () => invoke<Plan[]>("plans");
export const addPlan = (project: string, text: string) => invoke<Plan>("add_plan", { project, text });
/** Null takes the answer back. `goOn` goes to the next step. There are several steps if one answer is for several notes. */
export const answerStep = (plan: Which, steps: Step[], answer: Answer | null, goOn: boolean) =>
  invoke<void>("answer_step", { ...which(plan), keys: steps.map((step) => step.key), answer, goOn });
/** What's wrong at a step, typed in the notebook: a new note, or more about the note it checks. */
export const wrongAtStep = (plan: Which, key: string, text: string) => invoke<void>("wrong_at_step", { ...which(plan), key, text });
/** The same, with the notes you made there saying what. */
export const wrongAsNoted = (plan: Which, key: string) => invoke<void>("wrong_as_noted", { ...which(plan), key });
/** The app has the keyboard for that, for about two seconds. */
export const takePicture = (plan: Which, key: string, after: After) => invoke<void>("take_picture", { ...which(plan), key, after });
export const deletePicture = (plan: Which, picture: string) => invoke<void>("delete_picture", { ...which(plan), picture });
export const goToStep = (plan: Which, key: string) => invoke<void>("go_to_step", { ...which(plan), key });
export const planResults = (plan: Which) => invoke<Results>("plan_results", which(plan));
export const toldResults = (plan: Which, notes: string[]) => invoke<void>("told_results", { ...which(plan), notes });
/** `testers` is `anyone`, `everyone` or somebody's number. */
export const setTesters = (plan: Which, testers: string) => invoke<void>("set_testers", { ...which(plan), testers });
/** Whose answer counts at a step that you don't agree on. */
export const chooseAnswer = (plan: Which, key: string, person: number) => invoke<void>("choose_answer", { ...which(plan), key, person });
/** Ends the plan, or goes on with it. */
export const endPlan = (plan: Which, end: boolean) => invoke<void>("end_plan", { ...which(plan), end });
/** Takes the plan out of the archive. */
export const putPlanBack = (plan: Which) => invoke<void>("put_plan_back", which(plan));
export const deletePlan = (plan: Which) => invoke<void>("delete_plan", which(plan));
/** You're on it from now on, and the others can't answer it. `from` is who you take it over from. False if somebody else was
 *  quicker. */
export const startPlan = (plan: Which, from: number | null = null) => invoke<boolean>("start_plan", { ...which(plan), from });
/** You aren't on it any more. What you answered stays. */
export const handBack = (plan: Which) => invoke<void>("hand_back", which(plan));
/** The file that tells an agent how to write a plan for this project. */
export const planGuide = (project: string) => invoke<string>("plan_guide", { project });

/** From the step in the small box to a note about what's wrong there, and back. */
export const writeOnStep = () => invoke<void>("write_on_step");
export const backToStep = () => invoke<void>("back_to_step");
/** From a plan that somebody else is on to the next free one, in the small box. */
export const nextInBox = () => invoke<void>("next_in_box");
/** What to go on with after this plan in the small box. Null if there's nothing else to test now. */
export const planAfter = (plan: Which) => invoke<Plan | null>("plan_after", which(plan));
/** Shows this plan's step in the small box from now on. */
export const goOnInBox = (plan: Which) => invoke<void>("go_on_in_box", which(plan));
/** There may be a connection now. */
export const tryAgainInBox = () => invoke<void>("try_again_in_box");
/** Gives the app the keyboard. The step goes on showing. */
export const backToApp = () => invoke<void>("back_to_app");
