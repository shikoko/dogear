// What the notebook asks about the people in shared projects. The shapes match people_page.rs and invitation.rs.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export interface Person {
  /** Stays the same, whatever they're called. Whoever shares the project is 1. */
  number: number;
  name: string;
  /** What they were called before. */
  was: string[];
}

/** What someone's PC has of the project. */
export interface TheirPc {
  /** Of the app, when it ran last. Empty if it didn't say. */
  version: string;
  branch: string;
  commit: string;
  /** In commits. Null if there's nothing to compare with. */
  behind: number | null;
}

export interface Member {
  person: number;
  /** Makes the commits, tags and pushes. */
  git: boolean;
  /** When their Dogear was there last, in milliseconds. */
  last: number;
  pc: TheirPc | null;
}

/** An invitation that nobody has used yet. */
export interface Invited {
  id: number;
  until: number;
}

export interface SharedProject {
  /** Its folder's name. */
  project: string;
  /** You share it. Otherwise somebody shares it with you. */
  mine: boolean;
  /** Which cloud copy it's in: people have the same number in all the projects there. */
  at: string;
  /** Your number. 0 until it was reached. */
  me: number;
  /** Everyone who's in it, or was. */
  people: Person[];
  members: Member[];
  /** Only in your own. */
  invited: Invited[];
  /** Notes that don't fit. */
  waiting: number;
  /** Notes that are still to come or to be sent. */
  left: number;
  offline: boolean;
  problem: string;
}

export interface People {
  /** What you're called. Empty until you've said it. */
  called: string;
  /** Your own cloud copy is on, so you can share your projects. */
  canShare: boolean;
  projects: SharedProject[];
  /** The names of the projects that this PC isn't in any more, until you've read it. */
  out: string[];
}

/** What an invitation is for. */
export interface About {
  /** Who shares the project. */
  by: string;
  project: string;
  name: string;
  plans: number;
  notes: number;
  films: number;
}

/** The invitation that you've opened. */
export interface Invitation {
  /** Null while it's asked, or if it doesn't work. */
  about: About | null;
  /** Of its newest note, if it has one. */
  picture: string;
  problem: string;
  /** The folder of the project here, if you're in it already. */
  here: string | null;
}

export const people = () => invoke<People>("people");
export const seenOut = () => invoke<void>("seen_out");
export const callMe = (name: string) => invoke<void>("call_me", { name });
/** Gives the link to send. The first one shares the project. */
export const invite = (project: string, called: string) => invoke<string>("invite", { project, called });
export const takeBack = (project: string, invited: number) => invoke<void>("take_back", { project, invited });
export const removePerson = (project: string, person: number) => invoke<void>("remove_person", { project, person });
export const doesGit = (project: string, person: number, does: boolean) => invoke<void>("does_git", { project, person, does });
export const stopSharing = (project: string) => invoke<void>("stop_sharing", { project });
export const leaveProject = (project: string) => invoke<void>("leave_project", { project });

export const invitation = () => invoke<Invitation | null>("invitation");
/** Gives the name of the project's folder here. `exe` is the app that it's about on this PC, if you chose one. */
export const joinProject = (name: string, exe: string | null) => invoke<string>("join_project", { name, exe });
export const notNow = () => invoke<void>("not_now");

export const onPeople = (then: () => void) => listen("together", then);
