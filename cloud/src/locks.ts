// Who is on which test plan. Starting one locks it for the others, so that nobody tests the same thing twice. There's one
// place that says who was first, and this is it.

export interface Lock {
  plan: string;
  person: number;
  /** When they started, and when their last answer came, in milliseconds. */
  since: number;
  last: number;
}

export class Locks {
  constructor(private readonly sql: SqlStorage) {
    sql.exec(`CREATE TABLE IF NOT EXISTS locks (project TEXT, plan TEXT, person INTEGER, since INTEGER, last INTEGER, PRIMARY KEY (project, plan))`);
  }

  all(project: string): Lock[] {
    const all = this.sql.exec<Record<keyof Lock, SqlStorageValue>>("SELECT plan, person, since, last FROM locks WHERE project = ?", project);
    return [...all] as unknown as Lock[];
  }

  of(project: string, plan: string): Lock | undefined {
    return this.all(project).find((it) => it.plan === plan);
  }

  /**
   * Gives who has it after this, which is someone else if they were first. `from` is the one you take it over from: if a
   * third one was quicker, it stays theirs.
   */
  start(project: string, plan: string, person: number, from?: number): Lock {
    const now = this.of(project, plan);
    if (now && now.person !== from) return now;
    const at = Date.now();
    this.sql.exec("INSERT OR REPLACE INTO locks VALUES (?, ?, ?, ?, ?)", project, plan, person, at, at);
    return { plan, person, since: at, last: at };
  }

  answered(project: string, plan: string, person: number) {
    this.sql.exec("UPDATE locks SET last = ? WHERE project = ? AND plan = ? AND person = ?", Date.now(), project, plan, person);
  }

  /** It's finished, or handed back. Only whoever has it can do that. */
  back(project: string, plan: string, person: number) {
    this.sql.exec("DELETE FROM locks WHERE project = ? AND plan = ? AND person = ?", project, plan, person);
  }

  /** The plan is gone. */
  drop(project: string, plan: string) {
    this.sql.exec("DELETE FROM locks WHERE project = ? AND plan = ?", project, plan);
  }

  /** They've left. */
  leave(project: string, person: number) {
    this.sql.exec("DELETE FROM locks WHERE project = ? AND person = ?", project, person);
  }

  forget(project: string) {
    this.sql.exec("DELETE FROM locks WHERE project = ?", project);
  }
}
