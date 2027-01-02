// The cloud copy itself. There's one, and it does one thing at a time, so nothing is changed from two sides at once.
//
// The notes on your computer are the real ones. Dogear sends them here, and what an AI does here, or you with your iPhone, is
// kept as a list, which Dogear does again with the real notes. Until it has, it can't change anything here.
//
// A project that's shared is the other way around: what's here is what counts (shared.ts).
import { DurableObject } from "cloudflare:workers";
import { ask, type Asked } from "./asks";
import { type Env, random, Refused } from "./env";
import { FOR_AN_AI, FOR_DOGEAR, KEPT, toDownload, toSend } from "./links";
import { type FromAPhone, PhoneAsks, type Told } from "./phone-asks";
import { Phones } from "./phones";
import { Counter, MOST } from "./room";
import { look, type Pieces } from "./sent";
import { Shared } from "./shared";
import { type Change, newKey, Shelf } from "./shelf";
import { type Ran, type Reply, run, WAITS, type Wanted } from "./tools";

const SENT = "sent/";
/** Cloudflare lets a server ask its storage for 1,000 things in one call, and a video takes up to three. */
const MOST_AT_ONCE = 300;
/** An hour more than Dogear's links work, for a file that's still on its way then. */
const LATE = 60 * 60;

export interface News {
  /** Changes with everything that's changed here. */
  revision: number;
  /** What an AI did that Dogear hasn't, the oldest first. Each has a number. */
  done: { number: number; did: unknown }[];
  used: number;
  most: number;
  /** Which AI was here last, and when. */
  asked: { by: string; at: string } | null;
  version: string;
}

/** The pictures of a wiki's page, as `send_files` named them. Dogear's code reads the page itself (wiki_form.rs). */
const PICTURE = /^\W*(?:picture:)?\W*([\w-]+\.(?:png|jpe?g|webp))/gim;

const picturesIn = (text: unknown) => (typeof text === "string" ? [...text.matchAll(PICTURE)].map(([, name]) => name) : []);

/** What an AI gives a tool that's about files it sent. */
interface WithFiles {
  after_picture?: unknown;
  after_video?: unknown;
  video?: unknown;
}

interface Given {
  notes?: WithFiles[];
  films?: WithFiles[];
  pages?: unknown;
  pictures?: unknown;
}

interface Message {
  jsonrpc?: string;
  id?: unknown;
  method?: string;
  params?: { taskId?: unknown; name?: string; arguments?: Given };
}

export class Box extends DurableObject<Env> {
  private shelf!: Shelf;
  private counter!: Counter;
  private shared!: Shared;
  private phones!: Phones;
  private asks!: PhoneAsks;
  /** How often something changed since the server started. */
  private changes = 0;

  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    this.open();
  }

  private open() {
    const { sql } = this.ctx.storage;
    this.shelf = new Shelf(sql);
    this.counter = new Counter(sql);
    this.shared = new Shared(sql, this.shelf, this.counter, this.env);
    this.phones = new Phones(sql);
    this.asks = new PhoneAsks(this.phones, this.shelf, this.shared, this.counter, this.env, {
      changes: () => this.changes,
      keep: (ran, sent) => this.ctx.storage.transactionSync(() => this.keep(ran, sent)),
      tidy: () => this.tidyLater(),
    });
    sql.exec("CREATE TABLE IF NOT EXISTS done (number INTEGER PRIMARY KEY AUTOINCREMENT, did TEXT)");
    sql.exec("CREATE TABLE IF NOT EXISTS about (name TEXT PRIMARY KEY, value TEXT)");
    sql.exec("CREATE TABLE IF NOT EXISTS looked (wait TEXT PRIMARY KEY, answer TEXT)");
  }

  private about(name: string): string | undefined {
    return this.ctx.storage.sql.exec<{ value: string }>("SELECT value FROM about WHERE name = ?", name).toArray()[0]?.value;
  }

  private say(name: string, value: string) {
    this.ctx.storage.sql.exec("INSERT OR REPLACE INTO about VALUES (?, ?)", name, value);
  }

  private revision = () => Number(this.about("revision") ?? 0);

  private changed() {
    this.say("revision", String(this.revision() + 1));
    this.lookAgain();
  }

  /** Something is different, so whoever waits for it can't have the same answer any more. */
  private lookAgain() {
    this.changes += 1;
    this.ctx.storage.sql.exec("DELETE FROM looked");
  }

  /**
   * An AI's program asks every half a minute whether a wait is over, for days. Nearly always nothing has changed since, so
   * it gets the answer it had. That takes hardly any of what's free at Cloudflare.
   */
  private async askAboutAWait(message: Message, wait: string): Promise<unknown> {
    const { sql } = this.ctx.storage;
    const last = sql.exec<{ answer: string }>("SELECT answer FROM looked WHERE wait = ?", wait).toArray()[0];
    if (last) return { ...(JSON.parse(last.answer) as object), id: message.id };
    const before = this.changes;
    const { answer, soon } = await this.answer(message);
    if (this.changes === before && !soon) sql.exec("INSERT OR REPLACE INTO looked VALUES (?, ?)", wait, JSON.stringify(answer));
    return answer;
  }

  /** An AI's message, and its answer. Null if it wants none. */
  async ask(message: Message, by: string): Promise<unknown> {
    const wait = message.params?.taskId;
    if (message.method === "tasks/get" && typeof wait === "string") return this.askAboutAWait(message, wait);
    const { answer } = await this.answer(message);
    this.say("asked", JSON.stringify({ by, at: new Date().toISOString() }));
    return answer;
  }

  /** `soon` if it can be another one soon, without anything changing here. */
  private async answer(message: Message): Promise<{ answer: unknown; soon: boolean }> {
    try {
      const { sent, coming } = await this.lookAtSent(message);
      // Nothing waits from here until what changed is saved, so nothing comes in between.
      const question = { message, code: random(), fresh: random().slice(0, 12), files: this.shelf.sizes(), coming };
      const there = new Map([...this.shelf.texts(), ...this.shared.who()]).set(WAITS, { text: this.about("waits") ?? "{}", at: 0 });
      const ran = run(there, sent, question);
      const { reply, texts } = ran;
      this.ctx.storage.transactionSync(() => {
        const waits = texts.get(WAITS);
        if (waits !== undefined) {
          this.say("waits", waits);
          this.lookAgain();
        }
        texts.delete(WAITS);
        this.keep(ran, [...ran.taken].map(([path, name]) => ({ path, key: SENT + name })));
      });
      await this.tidyLater();
      return { answer: await this.filledIn(reply, question.code), soon: reply.soon };
    } catch (problem) {
      if (!(problem instanceof Refused)) throw problem;
      const result = { isError: true, content: [{ type: "text", text: problem.message }] };
      return { answer: { jsonrpc: "2.0", id: message.id, result }, soon: false };
    }
  }

  /** Keeps what Dogear's code changed, with the files that were sent for it, and for the PC what was done. */
  private keep({ reply, texts, moved }: Ran<Pick<Reply, "done">>, sent: { path: string; key: string }[]) {
    for (const [from, to] of moved) this.shelf.move(from, to);
    for (const [path, text] of texts) this.shelf.write(path, text, "cloud");
    this.shelf.share(sent, "cloud");
    // The files before the words that name them.
    const paths = [...moved.values(), ...sent.map(({ path }) => path), ...texts.keys(), ...moved.keys()];
    const own = this.shared.touch(paths);
    // Everyone gets what changed in a shared project, so there's nothing to do again. But what you've read is only yours.
    const isShared = (project: string) => this.shared.people.shared(project) !== undefined;
    const done = reply.done.filter(({ project, did }) => did === "page_opened" || !isShared(project));
    for (const did of done) this.ctx.storage.sql.exec("INSERT INTO done (did) VALUES (?)", JSON.stringify(did));
    if (done.length || own.length) this.changed();
    else if (paths.length) this.lookAgain();
  }

  /** What an iPhone wants (phone.ts). */
  async phone(asked: FromAPhone): Promise<Told> {
    return this.asks.ask(asked);
  }

  /**
   * The files an AI sent that it now has an answer, a film or a page with. For one that hasn't come, `coming` has when its link stops
   * working. Dogear's code says what's wrong with each.
   */
  private async lookAtSent(message: Message): Promise<{ sent: Map<string, Pieces>; coming: Record<string, number> }> {
    const sent = new Map<string, Pieces>();
    const coming: Record<string, number> = {};
    const { name: tool, arguments: said } = message.params ?? {};
    const all = tool === "ready_to_check" ? said?.notes : tool === "send_films" ? said?.films : [];
    const named = (Array.isArray(all) ? all : []).flatMap((it) => [it?.after_picture, it?.after_video, it?.video]);
    const texts = named.filter((it) => typeof it === "string").map((it) => it.trim().replace(/^[`"]+|[`"]+$/g, ""));
    // A page has the pictures from before too, and those aren't looked for.
    const pages = tool === "send_pages" ? said?.pages : tool === "change_page" ? said?.pictures : [];
    const pictures = (Array.isArray(pages) ? pages : []).flatMap(picturesIn).filter((name) => this.shelf.promised(SENT + name));
    const names = [...new Set([...texts, ...pictures])];
    if (names.length > MOST_AT_ONCE) {
      throw new Refused(`One call can have ${MOST_AT_ONCE} pictures and videos. Nothing is saved: give fewer at once.`);
    }
    await Promise.all(
      names.map(async (name) => {
        const promised = this.shelf.promised(SENT + name);
        if (!promised) return;
        const pieces = await look(promised.size, async (offset, length) => {
          this.counter.count({ reads: 1 });
          const file = await this.env.FILES.get(SENT + name, { range: { offset, length } });
          return file?.size === promised.size ? new Uint8Array(await file.arrayBuffer()) : undefined;
        });
        if (pieces) sent.set(name, pieces);
        else coming[name] = promised.until - (KEPT - FOR_AN_AI) * 1000;
      }),
    );
    return { sent, coming };
  }

  /** Puts the links and pictures where Dogear's code left a stand-in for them. */
  private async filledIn({ answer, wanted }: Reply, code: string): Promise<unknown> {
    if (!wanted.length) return answer;
    const filled = await Promise.all(wanted.map((it) => this.filling(it)));
    const text = JSON.stringify(answer).replace(new RegExp(`${code}-(\\d+)-`, "g"), (_, number: string) =>
      // Inside of text in JSON.
      JSON.stringify(filled[Number(number)]).slice(1, -1),
    );
    return JSON.parse(text);
  }

  private async filling(wanted: Wanted): Promise<string> {
    if (wanted.put === "room") {
      const key = this.shelf.promise(SENT + wanted.name, wanted.size, KEPT);
      if (!key) throw new Refused("The cloud copy is full, so nothing more can be sent. Say what changed without it, with `why_no_after`.");
      this.counter.count({ changes: 1 });
      return toSend(this.env, key, wanted.size, FOR_AN_AI);
    }
    const file = this.shelf.file(wanted.path);
    if (!file) throw new Refused("That file isn't here any more. Read the note again.");
    this.counter.count({ reads: 1 });
    if (wanted.put === "link") return toDownload(this.env, file.key, FOR_AN_AI);
    const picture = await this.env.FILES.get(file.key);
    if (!picture) throw new Refused("That picture isn't here any more. Read the note again.");
    return new Uint8Array(await picture.arrayBuffer()).toBase64();
  }

  news(): News {
    const done = [...this.ctx.storage.sql.exec<{ number: number; did: string }>("SELECT number, did FROM done ORDER BY number")];
    return {
      revision: this.revision(),
      done: done.map(({ number, did }) => ({ number, did: JSON.parse(did) })),
      used: this.shelf.used(),
      most: MOST,
      asked: JSON.parse(this.about("asked") ?? "null"),
      version: this.env.VERSION,
    };
  }

  /** What's here, for Dogear to compare. What's in a shared project isn't only its own. */
  have(): Record<string, string> {
    const where = this.shared.where();
    return Object.fromEntries(Object.entries(this.shelf.stamps()).filter(([path]) => !where(path)));
  }

  /** What someone's Dogear wants of a shared project. */
  async share(asked: Asked): Promise<unknown> {
    const answer = await ask(asked, this.shared, this.phones, {
      newCode: async (person) => {
        const { code, letters, until } = await this.phones.code(person);
        return { letters, until, link: `${this.env.ADDRESS}/phone#${code}` };
      },
      room: (sizes) => this.room({ sizes }),
      haveCome: (keys) => this.haveCome(keys),
      atOnce: (change) => this.ctx.storage.transactionSync(change),
      changed: () => this.lookAgain(),
      again: () => this.changed(),
      isBehind: (project) => this.news().done.some(({ did }) => (did as { project: string }).project === project),
    });
    // Not after each look for news, as that comes every half a minute from every PC.
    if (asked.what === "change") await this.tidyLater();
    return answer;
  }

  /** Links to send files to that belong together. Null if they don't all fit. */
  async room({ sizes }: { sizes: number[] }): Promise<{ key: string; link: string }[] | null> {
    if (this.shelf.used() + sizes.reduce((sum, size) => sum + size, 0) > MOST) return null;
    this.counter.count({ changes: sizes.length });
    const keys = sizes.flatMap((size) => this.shelf.promise(newKey(), size, FOR_DOGEAR + LATE) ?? []);
    await this.tidyLater();
    return Promise.all(keys.map(async (key, at) => ({ key, link: await toSend(this.env, key, sizes[at], FOR_DOGEAR) })));
  }

  /** A link to a file an AI sent, for Dogear to have it too. Null if it's gone. */
  async sent({ name }: { name: string }): Promise<{ link: string } | null> {
    const taken = this.ctx.storage.sql.exec<{ key: string }>("SELECT key FROM files WHERE key = ?", SENT + name).toArray()[0];
    if (!taken) return null;
    this.counter.count({ reads: 1 });
    return { link: await toDownload(this.env, taken.key, FOR_DOGEAR) };
  }

  /** Every file that was sent is there, as big as it should be. */
  private async haveCome(keys: string[]) {
    this.counter.count({ reads: keys.length });
    const came = await Promise.all(keys.map(async (key) => (await this.env.FILES.head(key))?.size === this.shelf.promised(key)?.size));
    if (came.includes(false)) throw new Refused("Not all of a file came. Send it again.");
  }

  /** `after` is the number of the last thing an AI did that Dogear has done too. */
  async change({ after, set, gone }: { after: number; set: Change[]; gone: string[] }): Promise<{ revision: number } | { behind: true }> {
    if ([...set.map(({ path }) => path), ...gone].some(this.shared.where())) {
      throw new Refused("One of these projects is shared now, which this Dogear doesn't know. Update Dogear.");
    }
    await this.haveCome(set.flatMap(({ key }) => key ?? []));
    const { sql } = this.ctx.storage;
    const revision = this.ctx.storage.transactionSync(() => {
      sql.exec("DELETE FROM done WHERE number <= ?", after);
      if (sql.exec("SELECT number FROM done LIMIT 1").toArray().length) return undefined;
      gone.forEach((path) => this.shelf.remove(path));
      set.forEach((change) => this.shelf.change(change));
      this.changed();
      return this.revision();
    });
    await this.tidyLater();
    return revision === undefined ? { behind: true } : { revision };
  }

  /** Deletes everything, before the server itself is deleted: a storage has to be empty for that. */
  async empty(): Promise<{ left: boolean }> {
    this.counter.count({ changes: 1 });
    const { objects, truncated } = await this.env.FILES.list();
    if (objects.length) await this.env.FILES.delete(objects.map(({ key }) => key));
    if (!truncated) {
      await this.ctx.storage.deleteAll();
      this.open();
    }
    return { left: truncated };
  }

  private async tidyLater() {
    const { keys, next } = this.shelf.unwanted();
    if (keys.length) await this.ctx.storage.setAlarm(Date.now() + 1000);
    else if (next && !(await this.ctx.storage.getAlarm())) await this.ctx.storage.setAlarm(next + 1000);
  }

  async alarm() {
    const { keys } = this.shelf.unwanted();
    if (keys.length) {
      await this.env.FILES.delete(keys);
      this.shelf.deleted(keys);
    }
    await this.tidyLater();
  }
}
