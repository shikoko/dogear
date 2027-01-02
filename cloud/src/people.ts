// Who may see which project. The one whose cloud copy this is shares a project and invites others to it, each with a link
// that works for one person. They only need Dogear: what they show here is a secret that their own Dogear made.
import { hash, random, Refused } from "./env";

/** The one whose cloud copy this is. */
export const OWNER = 1;
const DAY = 24 * 60 * 60 * 1000;
/** How long an invitation works. */
const INVITED = 7 * DAY;
/** When someone was here last is written down at most this often: every change of a row counts at Cloudflare. */
const SEEN_EVERY = 60 * 1000;
const LONGEST = 30;
/** Words that Dogear has beside the names, where you choose who a plan is for. */
const TAKEN = ["you", "anyone", "everyone", "someone"];
/** A secret that a Dogear makes is longer. */
const SHORTEST_SECRET = 32;

export interface Person {
  /** Stays the same, whatever they're called. Their colour comes from it too. */
  number: number;
  name: string;
  /** What they were called before: what they wrote then still has it. */
  was: string[];
}

export interface Member {
  person: number;
  /** Makes the commits, tags and pushes. */
  git: boolean;
  /** When their Dogear was here last, in milliseconds. */
  last: number;
  /** What their PC has of the project, as their Dogear says it. */
  pc: unknown;
}

export interface Invited {
  id: number;
  until: number;
}

/** The same for "Ana" and " ANA". */
const plain = (name: string) => name.normalize("NFKC").trim().toLowerCase();

export class People {
  constructor(private readonly sql: SqlStorage) {
    sql.exec(`
      CREATE TABLE IF NOT EXISTS people (number INTEGER PRIMARY KEY AUTOINCREMENT, hash TEXT UNIQUE, name TEXT);
      CREATE TABLE IF NOT EXISTS names (plain TEXT PRIMARY KEY, name TEXT, person INTEGER);
      CREATE TABLE IF NOT EXISTS shared (project TEXT PRIMARY KEY, name TEXT);
      CREATE TABLE IF NOT EXISTS members (project TEXT, person INTEGER, git INTEGER, last INTEGER, pc TEXT, gone INTEGER, PRIMARY KEY (project, person));
      CREATE TABLE IF NOT EXISTS invited (id INTEGER PRIMARY KEY AUTOINCREMENT, hash TEXT UNIQUE, project TEXT, until INTEGER, person INTEGER);
    `);
  }

  /** The number of whoever shows this. Only a stand-in for the secret is here (SHA-256). */
  known(hash: string): number | undefined {
    return this.sql.exec<{ number: number }>("SELECT number FROM people WHERE hash = ?", hash).toArray()[0]?.number;
  }

  /** Everyone this one shares a project with, and who has left one of those: what they wrote stays. */
  around(me: number): Person[] {
    const names = [...this.sql.exec<{ name: string; person: number }>("SELECT name, person FROM names")];
    const all = this.sql.exec<{ number: number; name: string }>(
      `SELECT number, name FROM people WHERE number IN (SELECT person FROM members WHERE project IN
        (SELECT project FROM members WHERE person = ? AND gone = 0)) ORDER BY number`,
      me,
    );
    return [...all].map((it) => ({
      ...it,
      was: names.filter(({ name, person }) => person === it.number && name !== it.name).map(({ name }) => name),
    }));
  }

  nameOf(person: number): string {
    return this.sql.exec<{ name: string }>("SELECT name FROM people WHERE number = ?", person).toArray()[0]?.name ?? "";
  }

  /** Nobody gets a name that somebody else has, or had. */
  call(person: number, wanted: string) {
    // eslint-disable-next-line no-control-regex
    const name = wanted.replace(/[\u0000-\u001f\u007f\u200b-\u200f\u2028-\u202e\u2066-\u2069]+/g, " ").trim();
    if (!name) throw new Refused("Say what you're called.");
    if ([...name].length > LONGEST) throw new Refused(`A name can have ${LONGEST} letters.`);
    const has = this.sql.exec<{ person: number }>("SELECT person FROM names WHERE plain = ?", plain(name)).toArray()[0];
    if (TAKEN.includes(plain(name)) || (has && has.person !== person)) {
      throw new Refused(`Somebody here is called ${name} already. Take another name.`);
    }
    this.sql.exec("INSERT OR REPLACE INTO names VALUES (?, ?, ?)", plain(name), name, person);
    this.sql.exec("UPDATE people SET name = ? WHERE number = ?", name, person);
  }

  projects(): string[] {
    return [...this.sql.exec<{ project: string }>("SELECT project FROM shared")].map(({ project }) => project);
  }

  /** The shared projects that someone is in. */
  projectsOf(person: number): string[] {
    const all = "SELECT project FROM members JOIN shared USING (project) WHERE person = ? AND gone = 0 ORDER BY shared.name";
    return [...this.sql.exec<{ project: string }>(all, person)].map(({ project }) => project);
  }

  /** What a shared project is called. Nothing if it isn't shared. */
  shared(project: string): string | undefined {
    return this.sql.exec<{ name: string }>("SELECT name FROM shared WHERE project = ?", project).toArray()[0]?.name;
  }

  /** `name` is what the owner calls the project, and `as` what they're called themselves. */
  share(project: string, name: string, as: string) {
    this.sql.exec("INSERT OR IGNORE INTO people (number, name) VALUES (?, '')", OWNER);
    this.call(OWNER, as);
    this.sql.exec("INSERT OR REPLACE INTO shared VALUES (?, ?)", project, name || project);
    this.add(project, OWNER, true);
  }

  unshare(project: string) {
    for (const table of ["shared", "members", "invited"]) this.sql.exec(`DELETE FROM ${table} WHERE project = ?`, project);
  }

  private add(project: string, person: number, git: boolean) {
    this.sql.exec(
      "INSERT INTO members VALUES (?, ?, ?, ?, 'null', 0) ON CONFLICT DO UPDATE SET gone = 0",
      project,
      person,
      Number(git),
      Date.now(),
    );
  }

  isIn(project: string, person: number): boolean {
    return this.sql.exec("SELECT 1 FROM members WHERE project = ? AND person = ? AND gone = 0", project, person).toArray().length > 0;
  }

  members(project: string): Member[] {
    const all = this.sql.exec<{ person: number; git: number; last: number; pc: string }>(
      "SELECT person, git, last, pc FROM members WHERE project = ? AND gone = 0 ORDER BY person",
      project,
    );
    return [...all].map((it) => ({ ...it, git: it.git > 0, pc: JSON.parse(it.pc) }));
  }

  remove(project: string, person: number) {
    if (person === OWNER) throw new Refused("It's your own project. Stop sharing it instead.");
    this.sql.exec("UPDATE members SET gone = 1, git = 0, pc = 'null' WHERE project = ? AND person = ?", project, person);
  }

  doesGit(project: string, person: number, does: boolean) {
    this.sql.exec("UPDATE members SET git = ? WHERE project = ? AND person = ?", Number(does), project, person);
  }

  /** Someone's Dogear is here. `pc` is only given when it's different. */
  here(project: string, person: number, pc?: unknown) {
    const now = Date.now();
    this.sql.exec("UPDATE members SET last = ? WHERE project = ? AND person = ? AND last < ?", now, project, person, now - SEEN_EVERY);
    if (pc !== undefined) {
      this.sql.exec("UPDATE members SET pc = ? WHERE project = ? AND person = ?", JSON.stringify(pc), project, person);
    }
  }

  /** What an invitation says in its link. Only a stand-in for it stays here. */
  async invite(project: string): Promise<{ code: string } & Invited> {
    const code = random();
    const [stands, until] = [await hash(code), Date.now() + INVITED];
    this.sql.exec("DELETE FROM invited WHERE until < ?", Date.now());
    const { id } = this.sql
      .exec<{ id: number }>("INSERT INTO invited (hash, project, until) VALUES (?, ?, ?) RETURNING id", stands, project, until)
      .one();
    return { code, id, until };
  }

  /** The ones nobody has used yet. */
  invited(project: string): Invited[] {
    const all = "SELECT id, until FROM invited WHERE project = ? AND person IS NULL AND until > ? ORDER BY id";
    return [...this.sql.exec<{ id: number; until: number }>(all, project, Date.now())];
  }

  takeBack(project: string, id: number) {
    this.sql.exec("DELETE FROM invited WHERE project = ? AND id = ?", project, id);
  }

  /** The project an invitation is for. `by` is who shows it, if they're known: one who has joined with it can come again. */
  invitedTo(stands: string, by?: number): string {
    const found = this.sql
      .exec<{ project: string; until: number; person: number | null }>("SELECT project, until, person FROM invited WHERE hash = ?", stands)
      .toArray()[0];
    const works = found && (found.person === null ? found.until > Date.now() : found.person === by && this.isIn(found.project, by));
    if (!works) throw new Refused("This invitation doesn't work any more. Ask for a new one.");
    return found.project;
  }

  /**
   * Lets someone in. Their Dogear made the secret, and shows it from then on. If its answer got lost, it asks again with
   * the same one, and that's all right.
   */
  join(stands: string, secret: string, hashed: string, name: string): { me: number; project: string } {
    if (secret.length < SHORTEST_SECRET) throw new Refused("That secret is too short.");
    const known = this.known(hashed);
    const project = this.invitedTo(stands, known);
    const me =
      known ?? this.sql.exec<{ number: number }>("INSERT INTO people (hash, name) VALUES (?, '') RETURNING number", hashed).one().number;
    this.call(me, name);
    this.add(project, me, false);
    this.sql.exec("UPDATE invited SET person = ? WHERE hash = ?", me, stands);
    return { me, project };
  }
}
