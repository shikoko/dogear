// Your story in the app is put aside before a test run, and comes back after it. Dogear gives the app the two commands for it
// by itself (story_kept.rs).
import type { Running } from "../api";
import { runsIn } from "./inApp";

const KEEP = "story keep";
const BACK = "story back";

/** What you say yes to if the app can't do that. story_kept.rs has the same words. */
export const NOT_KEPT = "This version can't keep your story safe, so what the run changes stays changed. Start it anyway?";

/** They're never in a plan. */
export const isForTheStory = (command: string) => [KEEP, BACK].includes(command.trim().toLowerCase().replace(/\s+/g, " "));

export const keepsStory = (project: string, apps: Running[]) => runsIn(project, KEEP, apps);

/** What you see of a run, with the commands for your story round it, or first that there are none. run_alone.rs compares it. */
export const roundTheStory = (project: string, apps: Running[], seen: string[]) => (keepsStory(project, apps) ? [KEEP, ...seen, BACK] : [NOT_KEPT, ...seen]);
