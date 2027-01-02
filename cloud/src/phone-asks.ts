// What an iPhone can ask, once it has shown its key. It sees and changes what its person does: the owner everything that's in
// the cloud copy, and everyone else the projects they're in. Dogear's own code reads and changes the notes
// (src-tauri/notes/src/phone.rs).
import { Said } from "./asks";
import { type Env, hash, random, Refused } from "./env";
import { KEPT } from "./links";
import { made, signed } from "./passkey";
import { OWNER } from "./people";
import type { Phone, Phones, Shown } from "./phones";
import type { Counter } from "./room";
import type { Shared } from "./shared";
import type { Shelf } from "./shelf";
import { type PhoneReply, type Ran, run } from "./tools";
import { belongs } from "./versions";

export interface FromAPhone {
  /** The last part of the address. */
  what: string;
  /** What its cookie has. Empty if it has none. */
  key: string;
  asked: object;
}

/** `key` is what the cookie has from now on, if that's something else. */
export interface Told {
  status: number;
  /** JSON, as it's sent. */
  said: string;
  key?: string;
}

/** What the cloud copy does for it. */
export interface PhoneHelps {
  /** How often something changed since the server started. */
  changes: () => number;
  /** Keeps what Dogear's code changed, and for the PC what was done. */
  keep: (ran: Ran<PhoneReply>, sent: { path: string; key: string }[]) => void;
  tidy: () => Promise<void>;
}

const told = (it: object, more: Partial<Told> = {}): Told => ({ status: 200, said: JSON.stringify(it), ...more });
const DONE = told({ done: true });
/** It was never let in, or it's been taken out. */
const OUT = told({ out: true }, { status: 401, key: "" });
const LOCKED = told({ locked: true }, { status: 423 });

/** What's sent along with each thing that changes a note. Dogear's code looks at what it says. */
const WITH: Record<string, string[]> = { fixed: ["id", "fix"], "still-wrong": ["id", "fix", "text"], "take-back": ["id"], note: ["text", "at"], page: ["name"] };
const LONGEST = 40_000;
const BIGGEST = 10_000_000;
/** How one begins. */
const JPEG = [0xff, 0xd8, 0xff];
/** What a picture's smaller copy has behind its name (src-tauri/notes/src/mcp/cloud.rs). */
const SMALL = ".small.jpg";
/** The pictures and videos that a note, a plan or a film can have. */
const SHOWN = /\.(png|jpe?g|gif|webp|mp4|webm)$/i;

export class PhoneAsks {
  /** Everything there is to see in a project, for a person, while nothing changes. */
  private readonly seen = new Map<string, { stamp: string; said: string }>();
  private readonly started = random().slice(0, 8);

  constructor(
    private readonly phones: Phones,
    private readonly shelf: Shelf,
    private readonly shared: Shared,
    private readonly counter: Counter,
    private readonly env: Env,
    private readonly box: PhoneHelps,
  ) {}

  async ask({ what, key, asked }: FromAPhone): Promise<Told> {
    const said = new Said(asked as Record<string, unknown>);
    if (what === "scanned") {
      await this.phones.scanned(said.text("code"));
      return DONE;
    }
    const stands = key ? await hash(key) : undefined;
    if (what === "in") {
      const [code, letters] = [said.perhaps("code", said.text), said.perhaps("letters", said.text)];
      const shown: Shown = code === undefined ? { letters: letters ?? "" } : { code };
      return told({ done: true }, { key: await this.phones.letIn(shown, stands) });
    }
    const phone = stands && this.phones.of(stands);
    if (!phone) return OUT;
    if (what === "out") {
      this.phones.remove(phone.number);
      return told({ done: true }, { key: "" });
    }
    if (what === "unlock") return told({ challenge: this.phones.challenge(phone), passkey: phone.passkey });
    if (what === "unlocked") return this.unlock(phone, said);
    if (this.phones.isLocked(phone)) return LOCKED;
    this.phones.here(phone);

    switch (what) {
      case "look":
        return this.look(phone, said);
      case "do":
        return this.once(phone, said, () => this.change(phone, said));
      case "picture":
        return this.once(phone, said, () => this.picture(phone, said, asked));
      case "file":
        return this.file(phone, said);
      case "lock-on":
        // Each phone has its own, or a second iPhone with the same Apple account would take the place of the first.
        return told({
          challenge: this.phones.challenge(phone),
          user: `dogear-${phone.number}-${random().slice(0, 8)}`,
          name: this.nameOf(phone),
        });
      case "lock-with": {
        const [client, about, its] = [said.text("client", LONGEST), said.text("about", LONGEST), said.text("public")];
        await made({ client, about }, its, this.phones.challenged(phone), this.env.ADDRESS);
        this.phones.lock(phone, said.text("passkey"), its);
        return DONE;
      }
      case "lock-off":
        this.phones.lock(phone, null, null);
        return DONE;
      default:
        return told({ problem: "There's no such thing here. Close Dogear on your iPhone, and open it again." }, { status: 404 });
    }
  }

  private async unlock(phone: Phone, said: Said): Promise<Told> {
    if (phone.passkey === null || phone.public === null) return DONE;
    const answer = { client: said.text("client", LONGEST), about: said.text("about", LONGEST), signature: said.text("signature") };
    await signed(answer, phone.public, this.phones.challenged(phone), this.env.ADDRESS);
    this.phones.unlocked(phone);
    return DONE;
  }

  private nameOf = ({ person }: Phone) => this.shared.people.nameOf(person);

  /** What the phone's person can see, and what it's called. */
  private projects({ person }: Phone): { project: string; name: string }[] {
    const { people } = this.shared;
    const named = (project: string, name?: string) => ({ project, name: people.shared(project) ?? name ?? project });
    if (person !== OWNER) return people.projectsOf(person).map((project) => named(project));
    const { apps, names } = JSON.parse(this.shelf.text("settings.json") ?? '{"apps":[],"names":{}}') as {
      apps: { project: string }[];
      names: Record<string, string>;
    };
    const all = new Set([...apps.map(({ project }) => project), ...people.projects()]);
    return [...all].map((project) => named(project, names[project])).sort((a, b) => a.name.localeCompare(b.name));
  }

  /** A project that the phone may see, or none. */
  private mine(phone: Phone, project: string): string {
    if (!this.projects(phone).some((it) => it.project === project)) throw new Refused("You can't see this project any more.");
    return project;
  }

  /** What's in a project as its person has it. Only the owner sees what's about the owner's PC, and what the owner has read. */
  private textsOf({ person }: Phone, project: string) {
    const all = [...this.shelf.textsOf(project)].filter(([path]) => person === OWNER || belongs(project, path));
    const who = `.shared/${project}/who.json`;
    const itsWho = [...this.shared.who(person)].filter(([path]) => path === who);
    return new Map([...all, ...itsWho]);
  }

  private async look(phone: Phone, said: Said): Promise<Told> {
    const projects = this.projects(phone);
    const wanted = [said.perhaps("project", said.text), phone.project];
    const project = (wanted.map((name) => projects.find((it) => it.project === name)).find(Boolean) ?? projects[0])?.project;
    const isOwner = phone.person === OWNER;
    const about = { me: { number: phone.person, name: this.nameOf(phone), locks: phone.passkey !== null, isOwner }, projects };
    if (project === undefined) return told({ ...about, project: "", stamp: "", people: [], seen: null });
    if (project !== phone.project) this.phones.shows(phone, project);
    // Whose notes and answers they are, if others are in it too.
    const people = this.shared.people.shared(project) === undefined ? [] : this.shared.people.around(phone.person);
    // Who is on which plan can change by itself, and what the project and everyone is called.
    const around = JSON.stringify([about, people, [...this.shared.who(phone.person)].map(([, { text }]) => text)]);
    const stands = (await hash(around)).slice(0, 16);
    // Nothing waits from here, so what it sees belongs to this stamp.
    const stamp = `${this.started}-${this.box.changes()}-${stands}-${project}`;
    if (said.perhaps("stamp", said.text) === stamp) return told({ same: true });
    const whose = `${phone.person}/${project}`;
    let seen = this.seen.get(whose);
    if (seen?.stamp !== stamp) {
      const { reply } = run(this.textsOf(phone, project), new Map(), { phone: { project, what: "look" } }, []);
      seen = { stamp, said: JSON.stringify(reply.answer) };
      // One for each of a few people. It's made again in a moment.
      if (this.seen.size > 4) this.seen.clear();
      this.seen.set(whose, seen);
    }
    // It's long, so it isn't read and written once more.
    return { status: 200, said: `${JSON.stringify({ ...about, project, stamp, people }).slice(0, -1)},"seen":${seen.said}}` };
  }

  /** The same thing isn't done twice, if the answer got lost on the way and the phone asks again. */
  private async once(phone: Phone, said: Said, act: () => Promise<Told> | Told): Promise<Told> {
    const once = said.text("once", 100);
    if (once && once === phone.once) return { status: 200, said: phone.told };
    const answer = await act();
    this.phones.did(phone, once, answer.said);
    return answer;
  }

  /** You say how a note is, make one, or open a page. */
  private change(phone: Phone, said: Said): Told {
    const project = this.mine(phone, said.text("project"));
    const what = said.text("what");
    const fields = WITH[what];
    if (!fields) throw new Refused("There's no such thing here. Close Dogear on your iPhone, and open it again.");
    // Nobody else's Dogear tells the cloud copy what they've read.
    if (what === "page" && phone.person !== OWNER) return DONE;
    const given = Object.fromEntries(fields.map((field) => [field, said.text(field, LONGEST)]));
    return this.tell(phone, { project, what, ...given }, said.perhaps("id", said.text));
  }

  private tell(phone: Phone, asked: { project: string; what: string } & Record<string, string>, note?: string, picture?: string): Told {
    const { project } = asked;
    // "Still wrong" gives the files of the fix other names.
    const files = note === undefined ? [] : this.shelf.filesIn(`${project}/${note}`).filter((path) => !path.endsWith(SMALL));
    const ran = run(this.textsOf(phone, project), new Map(), { phone: asked }, files);
    if (ran.reply.answer.problem !== undefined) throw new Refused(ran.reply.answer.problem);
    for (const [from, to] of [...ran.moved]) if (this.shelf.file(from + SMALL)) ran.moved.set(from + SMALL, to + SMALL);
    const sent = picture === undefined ? [] : [{ path: `${project}/${note}/picture.jpg`, key: picture }];
    const changed = [...ran.texts.keys(), ...ran.moved.values(), ...sent.map(({ path }) => path)];
    if (phone.person !== OWNER && !changed.every((path) => belongs(project, path))) throw new Refused("You can't change that.");
    this.box.keep(ran, sent);
    return told(ran.reply.answer);
  }

  /** The picture for a note that was made a moment ago. The phone has made it a JPEG of a size that fits. */
  private async picture(phone: Phone, said: Said, asked: { picture?: unknown }): Promise<Told> {
    const project = this.mine(phone, said.text("project"));
    const { picture } = asked;
    const isOne = (it: unknown): it is Uint8Array => it instanceof Uint8Array && it.length <= BIGGEST && JPEG.every((byte, at) => it[at] === byte);
    if (!isOne(picture)) throw new Refused("That picture can't be sent. Choose another one.");
    const name = `${random()}.jpg`;
    const key = this.shelf.promise(`sent/${name}`, picture.length, KEPT);
    if (!key) throw new Refused("The cloud copy is full, so the picture can't be sent. Your words are saved.");
    this.counter.count({ changes: 1 });
    await this.env.FILES.put(key, picture);
    await this.box.tidy();
    const id = said.text("id");
    return this.tell(phone, { project, what: "picture", id, sent: name }, id, key);
  }

  /** Where a picture or a video is, for the server to send. */
  private file(phone: Phone, said: Said): Told {
    const path = said.text("path");
    const project = this.mine(phone, path.slice(0, path.indexOf("/")));
    const small = said.yes("small") ? this.shelf.file(path + SMALL) : undefined;
    const file = small ?? this.shelf.file(path);
    const isIts = SHOWN.test(path) && (phone.person === OWNER || belongs(project, path));
    if (!file || !isIts) return told({ problem: "It isn't here." }, { status: 404 });
    this.counter.count({ reads: 1 });
    return told({ key: file.key, size: file.size, type: typeOf(small ? SMALL : path) });
  }
}

function typeOf(path: string): string {
  const ending = path.slice(path.lastIndexOf(".") + 1).toLowerCase();
  return `${/^(mp4|webm)$/.test(ending) ? "video" : "image"}/${ending === "jpg" ? "jpeg" : ending}`;
}
