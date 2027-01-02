// A project that several people work on. For it, what's here is what counts, and every PC follows it: nobody's Dogear can
// change something that somebody else changed since it last looked, and nobody sees a project they aren't in.
import { type Env, Refused } from "./env";
import { FOR_DOGEAR, toDownload } from "./links";
import { type Lock, Locks } from "./locks";
import { type Invited, type Member, OWNER, People, type Person } from "./people";
import { type Counter, MOST } from "./room";
import type { Shelf } from "./shelf";
import type { Kept } from "./tools";
import { belongs, type Changed, planOf, Versions } from "./versions";

/** Words in one file. A row can have 2 MB at Cloudflare. */
const LONGEST = 500_000;
/** What a PC has of a project, in letters. */
const MOST_ABOUT_A_PC = 4_000;
const MOST_LINKS = 300;

/** What a Dogear wants changed, and the number the file had when it last looked. 0 if there was none. */
export interface Edit {
  path: string;
  was: number;
  text?: string;
  key?: string;
}

/** One shared project, as it is for one person who's in it. */
export interface Project {
  name: string;
  members: Member[];
  locks: Lock[];
  /** Only for the owner. */
  invited?: Invited[];
  changed: Changed[];
  more: boolean;
}

export type Answered =
  | { numbers: Record<string, number> }
  /** Somebody was quicker, so nothing is changed. Look first. */
  | { behind: string[] }
  /** Somebody else is on the plan these answers are for, so nothing is changed. */
  | { locked: Lock };

export class Shared {
  readonly people: People;
  readonly locks: Locks;
  readonly versions: Versions;

  constructor(
    sql: SqlStorage,
    private readonly shelf: Shelf,
    private readonly counter: Counter,
    private readonly env: Env,
  ) {
    this.people = new People(sql);
    this.locks = new Locks(sql);
    this.versions = new Versions(sql);
  }

  /** The shared project a file is in, if it's in one. What `pc.json` says is only about the owner's PC, so it's in none. */
  where(): (path: string) => string | undefined {
    const shared = new Set(this.people.projects());
    return (path) => {
      const project = path.slice(0, path.indexOf("/"));
      return shared.has(project) && belongs(project, path) ? project : undefined;
    };
  }

  /**
   * What Dogear keeps on a PC about who is who and who is on which plan (src-tauri/notes/src/who.rs), as the owner's has it:
   * the AI is theirs. Or as it is for someone else, with their phone.
   */
  who(me = OWNER): Map<string, Kept> {
    const names = Object.fromEntries(this.people.around(me).map(({ number, name }) => [number, name]));
    const of = (project: string) => {
      const all = this.people.members(project);
      const [members, git] = [all, all.filter((it) => it.git)].map((some) => some.map((it) => it.person));
      return JSON.stringify({ me, names, members, git, locks: this.locks.all(project) });
    };
    return new Map(this.people.projects().map((project) => [`.shared/${project}/who.json`, { text: of(project), at: 0 }]));
  }

  /** An AI changed these here, or gave a note a file. Gives the ones that are only the owner's. */
  touch(paths: string[]): string[] {
    const where = this.where();
    return paths.filter((path) => {
      const project = where(path);
      if (project) this.versions.touch(project, [path]);
      return !project;
    });
  }

  /** What was in the copy of the project already is shared as it is. */
  share(project: string, name: string, as: string) {
    if (!belongs(project, `${project}/plans/a.md`)) throw new Refused("A project with this name can't be shared.");
    const already = this.people.shared(project) !== undefined;
    this.people.share(project, name, as);
    if (already) return;
    const there = Object.keys(this.shelf.stamps()).filter((path) => belongs(project, path));
    // A note's files and a plan's pictures come before the words that name them.
    const words = (path: string) => Number(/\/note\.json$|\/plans\/[^/]+\.json$/.test(path));
    this.versions.touch(project, there.sort((a, b) => words(a) - words(b)));
  }

  unshare(project: string) {
    this.people.unshare(project);
    this.locks.forget(project);
    this.versions.forget(project);
  }

  leave(project: string, person: number) {
    this.people.remove(project, person);
    this.locks.leave(project, person);
  }

  /** `since` has the number each project was seen with last. One they aren't in, or not any more, has nothing. */
  news(me: number, since: Record<string, number>, pc: Record<string, unknown>) {
    const projects: Record<string, Project | null> = {};
    for (const [project, number] of Object.entries(since)) {
      const name = this.people.shared(project);
      if (name === undefined || !this.people.isIn(project, me)) {
        projects[project] = null;
        continue;
      }
      if (JSON.stringify(pc[project] ?? null).length > MOST_ABOUT_A_PC) throw new Refused("That's too much about one PC.");
      this.people.here(project, me, pc[project]);
      const [members, locks] = [this.people.members(project), this.locks.all(project)];
      const invited = me === OWNER ? { invited: this.people.invited(project) } : {};
      projects[project] = { name, members, locks, ...invited, ...this.versions.after(project, number) };
    }
    const people: Person[] = this.people.around(me);
    return { me, people, projects, used: this.shelf.used(), most: MOST };
  }

  /** Everything or nothing. What's sent has come already, and its room says how big it is. */
  change(project: string, me: number, set: Edit[], gone: Edit[]): Answered {
    const all = [...set, ...gone];
    for (const { path, text } of all) {
      if (!belongs(project, path)) throw new Refused("A shared project can't have a file like that.");
      if (text !== undefined && text.length > LONGEST) throw new Refused("That's too long to share.");
    }
    const behind = all.filter(({ path, was }) => this.versions.of(path) !== was).map(({ path }) => path);
    if (behind.length) return { behind };
    const plans = new Set(all.flatMap(({ path }) => planOf(project, path) ?? []));
    for (const lock of this.locks.all(project)) {
      if (plans.has(lock.plan) && lock.person !== me) return { locked: lock };
    }
    for (const { path } of gone) {
      this.shelf.remove(path);
      const plan = /\/plans\/([^/]+)\.md$/.exec(path)?.[1];
      if (plan) this.locks.drop(project, plan);
    }
    // The files before the words that are about them.
    const inOrder = [...set].sort((a, b) => Number(a.text !== undefined) - Number(b.text !== undefined));
    for (const { path, text, key } of inOrder) {
      if (text === undefined && key === undefined) throw new Refused("There's nothing to change in one of the files.");
      this.shelf.change({ path, stamp: "shared", text, key });
    }
    for (const plan of plans) this.locks.answered(project, plan, me);
    return { numbers: this.versions.touch(project, [...inOrder, ...gone].map(({ path }) => path)) };
  }

  /** Links to files, for a PC to have them too. Null for one that's gone. */
  async links(project: string, paths: string[]): Promise<(string | null)[]> {
    if (paths.length > MOST_LINKS) throw new Refused(`One answer can have ${MOST_LINKS} links.`);
    const files = paths.map((path) => (belongs(project, path) ? this.shelf.file(path) : undefined));
    this.counter.count({ reads: files.filter(Boolean).length });
    return Promise.all(files.map((file) => (file ? toDownload(this.env, file.key, FOR_DOGEAR) : null)));
  }

  /** A link to the newest note's picture, for the page of an invitation in Dogear. Null if there's none. */
  async picture(project: string): Promise<string | null> {
    const notes = this.versions.paths(project).filter((path) => /^[^/]+\/[^/]+\/note\.json$/.test(path));
    // They're called after the time they were made.
    for (const path of notes.sort().reverse()) {
      const { picture } = JSON.parse(this.shelf.text(path) ?? "{}") as { picture?: unknown };
      const file = typeof picture === "string" && this.shelf.file(path.replace(/note\.json$/, picture));
      if (!file) continue;
      this.counter.count({ reads: 1 });
      return toDownload(this.env, file.key, FOR_DOGEAR);
    }
    return null;
  }

  /** What someone sees before they join. */
  about(project: string) {
    const paths = this.versions.paths(project).map((path) => path.slice(project.length + 1));
    const count = (like: RegExp) => paths.filter((path) => like.test(path)).length;
    return {
      by: this.people.nameOf(OWNER),
      project,
      name: this.people.shared(project) ?? project,
      plans: count(/^plans\/[^/]+\.md$/),
      notes: count(/^[^/]+\/note\.json$/),
      films: count(/^films\/[^/]+\/film\.json$/),
    };
  }
}
