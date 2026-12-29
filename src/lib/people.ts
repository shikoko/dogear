import type { Invited, Member, People, Person, SharedProject, TheirPc } from "../peopleApi";
import type { Plan } from "../planApi";
import { othersAnswers } from "./each";
import { ago } from "./notes";
import { isTaken } from "./plans";

/** How many colours there are for names (styles/person.css). */
const COLOURS = 8;
/** Their Dogear says every half a minute that it's there, and that's written down at most once a minute. */
const NOW = 2 * 60_000;

/** The same colour for the same person everywhere. */
export const colourOf = (person: number) => ((person - 1) % COLOURS) + 1;

/** One who left long ago can be missing. */
export const personOf = (shared: SharedProject, number: number): Person =>
  shared.people.find((it) => it.number === number) ?? { number, name: "Somebody", was: [] };

/** Whoever shares a project. */
export const SHARER = 1;
export const sharerOf = (shared: SharedProject) => personOf(shared, SHARER);

/** Who answered a plan's steps, whoever answered the most of them first. What has nobody's number is from the one who shares
    the project: it's from before the others came. */
export function testersOf(plan: Plan): number[] {
  const count = new Map<number, number>();
  for (const { by = SHARER } of [...Object.values(plan.answers), ...othersAnswers(plan)]) count.set(by, (count.get(by) ?? 0) + 1);
  return [...count].sort(([, a], [, b]) => b - a).map(([by]) => by);
}

/** Someone else in the project, for Home. */
export interface Doing {
  member: Member;
  person: Person;
  /** The plan they're on. */
  on: Plan | undefined;
}

/** What the others are doing: the ones on a plan first, and then whoever was there last. */
export function doing(shared: SharedProject, plans: Plan[]): Doing[] {
  const others = shared.members.filter((it) => it.person !== shared.me);
  const all = others.map((member) => ({
    member,
    person: personOf(shared, member.person),
    on: plans.find((plan) => plan.held?.number === member.person && isTaken(plan)),
  }));
  return all.sort((a, b) => Number(!!b.on) - Number(!!a.on) || b.member.last - a.member.last);
}

/** "Here now", or "Here 3 minutes ago". */
export function lastHere({ last }: Pick<Member, "last">, now = Date.now()): string {
  return now - last < NOW ? "Here now" : `Here ${ago(new Date(last).toISOString(), new Date(now))}`;
}

/** "until 5 January", the way their PC writes a day. */
export const until = ({ until }: Invited) => `until ${new Date(until).toLocaleDateString([], { day: "numeric", month: "long" })}`;

/** What someone's PC has, in words. Empty if nobody knows. */
export function onTheirPc(pc: TheirPc | null): { words: string; isBehind: boolean; short: string } {
  if (!pc) return { words: "", isBehind: false, short: "" };
  const { version, branch, behind } = pc;
  const isBehind = !!behind;
  const commits = behind === 1 ? "1 commit" : `${behind} commits`;
  const on = branch && (isBehind ? `${commits} behind on ${branch}` : behind === 0 ? `Up to date on ${branch}` : `On ${branch}`);
  const ran = version && `${on ? "last" : "Last"} ran ${version}`;
  // Where there's no room for the branch.
  const short = isBehind ? (version ? `On ${version}, ${commits} behind` : `${commits} behind`) : "";
  return { words: [on, ran].filter(Boolean).join(", "), isBehind, short };
}

/** Someone you test with, in any project. */
export interface Known {
  /** Tells them apart. Two people in two cloud copies can have the same name. */
  key: string;
  person: Person;
  projects: SharedProject[];
  last: number;
}

/** Everyone but you, the ones who were there last first. */
export function everyone({ projects }: People): Known[] {
  const all = new Map<string, Known>();
  for (const shared of projects) {
    for (const { person, last } of shared.members) {
      if (person === shared.me) continue;
      const key = `${shared.at} ${person}`;
      const known = all.get(key) ?? { key, person: personOf(shared, person), projects: [], last: 0 };
      all.set(key, { ...known, projects: [...known.projects, shared], last: Math.max(known.last, last) });
    }
  }
  return [...all.values()].sort((a, b) => b.last - a.last);
}
