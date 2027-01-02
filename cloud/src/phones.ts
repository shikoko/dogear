// The iPhones that are let in. Dogear on the PC shows a code, and whoever shows it here first gets a key for one phone. Only
// stand-ins for both are kept (SHA-256). A phone sees what the person whose Dogear made the code sees.
import { hash, random, Refused } from "./env";

const MINUTE = 60 * 1000;
/** How long a code works. */
const WORKS = 5 * MINUTE;
/** And once the iPhone's camera has read it, as Dogear still has to be put on the Home Screen then. */
const LONGER = 10 * MINUTE;
/** A phone that was away this long has to be unlocked again, if it has a lock. */
const AWAY = 5 * MINUTE;
/** When it was here last is written down at most this often: every change of a row counts at Cloudflare. */
const SEEN_EVERY = MINUTE;
/** Wrong letters, and then the letters don't work any more. The code to scan still does, as nobody can guess that. */
const TRIES = 10;
/** Nothing that looks like something else. There are 32, so that each is as likely as the others. */
const LETTERS = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

const GONE = "This code doesn't work any more. Show a new one in Dogear on your PC.";

export interface Phone {
  number: number;
  person: number;
  made: number;
  last: number;
  /** The project it shows. */
  project: string;
  /** What opens it with Face ID: the name and the public half of its passkey (passkey.ts). */
  passkey: string | null;
  public: string | null;
  /** What it did last, and what it was told then. If that got lost on the way, it asks again. */
  once: string;
  told: string;
}

/** What anyone shows to come in: the code from the picture, or the letters under it. */
export type Shown = { code: string } | { letters: string };

const plain = (letters: string) => letters.toUpperCase().replace(/[^A-Z0-9]/g, "");

export class Phones {
  constructor(private readonly sql: SqlStorage) {
    sql.exec(`
      CREATE TABLE IF NOT EXISTS phones (number INTEGER PRIMARY KEY AUTOINCREMENT, hash TEXT UNIQUE, person INTEGER,
        made INTEGER, last INTEGER, project TEXT DEFAULT '', passkey TEXT, public TEXT, challenge TEXT, until INTEGER DEFAULT 0,
        once TEXT DEFAULT '', told TEXT DEFAULT '');
      CREATE TABLE IF NOT EXISTS codes (person INTEGER PRIMARY KEY, hash TEXT, letters TEXT, until INTEGER,
        scanned INTEGER DEFAULT 0, tries INTEGER DEFAULT 0);
    `);
  }

  /** A new code for one phone. The one before it doesn't work any more. */
  async code(person: number): Promise<{ code: string; letters: string; until: number }> {
    const code = random();
    const letters = Array.from(crypto.getRandomValues(new Uint8Array(8)), (byte) => LETTERS[byte % LETTERS.length]).join("");
    const [one, other, until] = [await hash(code), await hash(letters), Date.now() + WORKS];
    this.sql.exec("INSERT OR REPLACE INTO codes (person, hash, letters, until) VALUES (?, ?, ?, ?)", person, one, other, until);
    return { code, letters: `${letters.slice(0, 4)}-${letters.slice(4)}`, until };
  }

  /** Whether someone's code still waits, for their Dogear to show. */
  waits(person: number): { until: number; scanned: boolean } | null {
    const waiting = "SELECT until, scanned FROM codes WHERE person = ? AND until > ?";
    const [code] = this.sql.exec<{ until: number; scanned: number }>(waiting, person, Date.now());
    return code ? { until: code.until, scanned: code.scanned > 0 } : null;
  }

  hide(person: number) {
    this.sql.exec("DELETE FROM codes WHERE person = ?", person);
  }

  /** The camera has read it. It works a while longer, but only once. */
  async scanned(code: string) {
    const stands = await hash(code);
    const now = Date.now();
    const found = this.sql.exec("SELECT 1 FROM codes WHERE hash = ? AND until > ?", stands, now).toArray();
    if (!found.length) throw new Refused(GONE);
    this.sql.exec("UPDATE codes SET scanned = 1, until = ? WHERE hash = ? AND scanned = 0", now + LONGER, stands);
  }

  /** Lets a phone in, and gives the key that it shows from then on. `before` stands for the one it had, if it had one. */
  async letIn(shown: Shown, before?: string): Promise<string> {
    const stands = await hash("code" in shown ? shown.code : plain(shown.letters));
    const key = random() + random();
    const its = await hash(key);
    // Nothing waits from here, so that a code can't be used twice.
    const now = Date.now();
    this.sql.exec("DELETE FROM codes WHERE until <= ?", now);
    const right = "code" in shown ? "hash = ?" : `letters = ? AND tries < ${TRIES}`;
    const [found] = this.sql.exec<{ person: number }>(`DELETE FROM codes WHERE ${right} RETURNING person`, stands);
    if (!found) {
      if ("letters" in shown) this.sql.exec("UPDATE codes SET tries = tries + 1");
      throw new Refused("code" in shown ? GONE : "Those aren't the letters. Show a new code in Dogear on your PC.");
    }
    if (before) this.sql.exec("DELETE FROM phones WHERE hash = ? AND person = ?", before, found.person);
    this.sql.exec("INSERT INTO phones (hash, person, made, last) VALUES (?, ?, ?, ?)", its, found.person, now, now);
    return key;
  }

  /** The phone that shows this key. */
  of(stands: string): Phone | undefined {
    const all = "SELECT number, person, made, last, project, passkey, public, once, told FROM phones WHERE hash = ?";
    return (this.sql.exec(all, stands).toArray() as unknown as Phone[])[0];
  }

  all(person?: number): Phone[] {
    const all = "SELECT number, person, made, last, passkey FROM phones WHERE ? IS NULL OR person = ? ORDER BY number";
    return this.sql.exec(all, person ?? null, person ?? null).toArray() as unknown as Phone[];
  }

  isLocked = ({ passkey, last }: Phone) => passkey !== null && Date.now() - last > AWAY;

  /** It's here now. */
  here({ number, last }: Phone) {
    const now = Date.now();
    if (now - last > SEEN_EVERY) this.sql.exec("UPDATE phones SET last = ? WHERE number = ?", now, number);
  }

  shows({ number }: Phone, project: string) {
    this.sql.exec("UPDATE phones SET project = ? WHERE number = ?", project, number);
  }

  did({ number }: Phone, once: string, told: string) {
    this.sql.exec("UPDATE phones SET once = ?, told = ? WHERE number = ?", once, told, number);
  }

  /** Something new that the phone has to sign with its passkey, or make one for. */
  challenge({ number }: Phone): string {
    const challenge = random();
    this.sql.exec("UPDATE phones SET challenge = ?, until = ? WHERE number = ?", challenge, Date.now() + WORKS, number);
    return challenge;
  }

  /** What it was. It only works once. */
  challenged({ number }: Phone): string {
    const [it] = this.sql.exec<{ challenge: string | null; until: number }>("SELECT challenge, until FROM phones WHERE number = ?", number);
    this.sql.exec("UPDATE phones SET challenge = NULL WHERE number = ?", number);
    if (!it?.challenge || it.until < Date.now()) throw new Refused("That took too long. Try again.");
    return it.challenge;
  }

  /** From now on Face ID opens it, or nothing does if there's none. */
  lock({ number }: Phone, passkey: string | null, its: string | null) {
    this.sql.exec("UPDATE phones SET passkey = ?, public = ? WHERE number = ?", passkey, its, number);
  }

  unlocked({ number }: Phone) {
    this.sql.exec("UPDATE phones SET last = ? WHERE number = ?", Date.now(), number);
  }

  /** It can't come in any more, from now on. `person` is whose it has to be, if that counts. */
  remove(number: number, person?: number) {
    this.sql.exec("DELETE FROM phones WHERE number = ? AND (? IS NULL OR person = ?)", number, person ?? null, person ?? null);
  }
}
