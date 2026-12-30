// What's changed in a shared project, and when. Every change of a file gets the next number, so a Dogear only asks for what
// came after the last number it saw. That's also how it's told that something was deleted.

export interface Changed {
  path: string;
  number: number;
  /** One of these, or neither if it's gone. */
  text?: string;
  size?: number;
  /** When the words were changed, in milliseconds. */
  at?: number;
}

/** Words that go in one answer, in letters. The rest is for the next one. */
const MOST_WORDS = 4_000_000;
/** And how many files it can be about. */
const MOST_FILES = 5_000;

/** No way out of the folder it's in, and nothing that Windows takes for something else. */
const PART = /^(?![. ])(?!(?:con|prn|aux|nul|com\d|lpt\d)(?:\.|$))[^\\/:*?"<>|\p{Cc}]{1,200}(?<![. ])$/iu;
/** A note's own files, and the ones of plans and films. Nothing that could run. */
const FILE = /\.(json|md|txt|log|png|jpe?g|gif|webp|mp4|webm)$/i;
/** In the project: `plans`, the plan's folder, and a file in it. */
const DEEPEST = 3;

/** Whether Dogear could have such a file in this project. Every PC looks at this itself too. */
export function belongs(project: string, path: string): boolean {
  if (!PART.test(project) || !path.startsWith(`${project}/`)) return false;
  const parts = path.slice(project.length + 1).split("/");
  return parts.length >= 2 && parts.length <= DEEPEST && parts.every((part) => PART.test(part)) && FILE.test(path);
}

/** The plan that these answers, or what its commands did, or its pictures, are of. */
export function planOf(project: string, path: string): string | undefined {
  const found = /^plans\/([^/]+?)(?:\.json|\.(?:printed|pictures)\/[^/]+)$/.exec(path.slice(project.length + 1));
  return found?.[1];
}

export class Versions {
  constructor(private readonly sql: SqlStorage) {
    sql.exec(`
      CREATE TABLE IF NOT EXISTS versions (path TEXT PRIMARY KEY, project TEXT, number INTEGER);
      CREATE INDEX IF NOT EXISTS versions_by_number ON versions (project, number);
      CREATE TABLE IF NOT EXISTS last_number (one INTEGER PRIMARY KEY, number INTEGER);
      INSERT OR IGNORE INTO last_number VALUES (1, 0);
    `);
  }

  last(): number {
    return this.sql.exec<{ number: number }>("SELECT number FROM last_number").one().number;
  }

  /** 0 for one that was never there. */
  of(path: string): number {
    return this.sql.exec<{ number: number }>("SELECT number FROM versions WHERE path = ?", path).toArray()[0]?.number ?? 0;
  }

  /** These are different now, or gone. The order counts: a note's words come after its files. */
  touch(project: string, paths: string[]): Record<string, number> {
    let number = this.last();
    const numbers: Record<string, number> = {};
    for (const path of paths) {
      numbers[path] = ++number;
      this.sql.exec("INSERT OR REPLACE INTO versions VALUES (?, ?, ?)", path, project, number);
    }
    this.sql.exec("UPDATE last_number SET number = ? WHERE one = 1", number);
    return numbers;
  }

  /** What came after this number, the oldest first. `more` if that isn't all. */
  after(project: string, number: number): { changed: Changed[]; more: boolean } {
    const all = this.sql.exec<{ path: string; number: number; text: string | null; at: number; size: number | null }>(
      `SELECT path, number, text, at, size FROM versions LEFT JOIN texts USING (path) LEFT JOIN files USING (path)
       WHERE project = ? AND number > ? ORDER BY number`,
      project,
      number,
    );
    const changed: Changed[] = [];
    let words = 0;
    for (const { path, number, text, at, size } of all) {
      if (changed.length && (words + (text?.length ?? 0) > MOST_WORDS || changed.length === MOST_FILES)) return { changed, more: true };
      words += text?.length ?? 0;
      changed.push({ path, number, ...(text !== null ? { text, at } : size !== null ? { size } : {}) });
    }
    return { changed, more: false };
  }

  /** How much there is of something, for an invitation. */
  paths(project: string): string[] {
    const all = `SELECT path FROM versions WHERE project = ?
      AND (EXISTS (SELECT 1 FROM texts WHERE texts.path = versions.path) OR EXISTS (SELECT 1 FROM files WHERE files.path = versions.path))`;
    return [...this.sql.exec<{ path: string }>(all, project)].map(({ path }) => path);
  }

  forget(project: string) {
    this.sql.exec("DELETE FROM versions WHERE project = ?", project);
  }
}
