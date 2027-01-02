// What a Dogear can ask of a shared project, and who may ask it.
import { hash, Refused } from "./env";
import { OWNER } from "./people";
import type { Phone, Phones } from "./phones";
import type { Edit, Shared } from "./shared";

export interface Asked {
  /** The last part of the address. */
  what: string;
  /** It's the Dogear that made the cloud copy. */
  owner: boolean;
  /** What it showed, and a stand-in for that. */
  secret: string;
  hash: string;
  asked: object;
}

/** What the cloud copy does for it. */
export interface Helps {
  room: (sizes: number[]) => Promise<{ key: string; link: string }[] | null>;
  haveCome: (keys: string[]) => Promise<void>;
  /** All of it or, if something goes wrong, nothing. */
  atOnce: <Of>(change: () => Of) => Of;
  changed: () => void;
  /** The owner's Dogear has to look at everything that's only its own again. */
  again: () => void;
  /** A code to let an iPhone in, and the link in it. */
  newCode: (person: number) => Promise<{ letters: string; until: number; link: string }>;
  /** An AI did something in the project that the owner's Dogear hasn't yet. */
  isBehind: (project: string) => boolean;
}

/** Any Dogear, and any phone, can send anything, so each of these is looked at before it's used. */
export class Said {
  constructor(private readonly said: Record<string, unknown>) {}

  private get<Of>(name: string, is: (it: unknown) => boolean): Of {
    const it = this.said[name];
    if (!is(it)) throw new Refused(`Dogear sent something else than the cloud copy knows (${name}).`);
    return it as Of;
  }

  text = (name: string, most = 1_000) => this.get<string>(name, (it) => typeof it === "string" && it.length <= most);
  number = (name: string) => this.get<number>(name, Number.isSafeInteger);
  yes = (name: string) => this.get<boolean>(name, (it) => typeof it === "boolean");
  numbers = (name: string) => this.get<number[]>(name, (it) => Array.isArray(it) && it.every((one) => Number.isSafeInteger(one) && one >= 0));
  texts = (name: string) => this.get<string[]>(name, (it) => Array.isArray(it) && it.every((one) => typeof one === "string"));
  perhaps = <Of>(name: string, get: (name: string) => Of) => (this.said[name] === undefined ? undefined : get(name));
  /** Something for each project. */
  each = <Of>(name: string) => this.get<Record<string, Of>>(name, (it) => typeof it === "object" && it !== null && !Array.isArray(it));
  edits = (name: string) => this.get<Edit[]>(name, (it) => Array.isArray(it) && it.every(isEdit));
}

function isEdit(it: unknown): boolean {
  const { path, was, text, key } = (it ?? {}) as Partial<Record<keyof Edit, unknown>>;
  const words = [text, key].every((one) => one === undefined || typeof one === "string");
  return typeof path === "string" && Number.isSafeInteger(was) && words;
}

/** Only for the one whose cloud copy this is. */
const OWNERS = ["share", "unshare", "invite", "take-back", "remove", "git"];
const DONE = { done: true };

/** One of the phones that are in, for the page in Dogear. `sees` is nothing if that's every project. */
const seenBy =
  ({ people }: Shared) =>
  ({ number, person, made, last, passkey }: Phone) => ({
    number,
    person: { number: person, name: people.nameOf(person) },
    made,
    last,
    locks: passkey !== null,
    sees: person === OWNER ? null : people.projectsOf(person).map((project) => people.shared(project) ?? project),
  });

/** Nothing if there's no such thing to ask. */
export async function ask(from: Asked, shared: Shared, phones: Phones, box: Helps): Promise<unknown> {
  const { what, owner, secret, hash: hashed, asked } = from;
  const { people, locks } = shared;
  const said = new Said(asked as Record<string, unknown>);

  // An invitation is enough for these.
  if (what === "invitation" || what === "picture" || what === "join") {
    const stands = await hash(said.text("code"));
    if (what === "invitation") return shared.about(people.invitedTo(stands, people.known(hashed)));
    if (what === "picture") return shared.picture(people.invitedTo(stands, people.known(hashed)));
    const joined = box.atOnce(() => people.join(stands, secret, hashed, said.text("name")));
    box.changed();
    return joined;
  }

  const me = owner ? OWNER : people.known(hashed);
  if (me === undefined) throw new Refused("This Dogear isn't in a project here.");
  if (what === "news") return shared.news(me, said.each<number>("since"), said.each<unknown>("pc"));
  if (what === "name") {
    box.atOnce(() => people.call(me, said.text("name")));
    return DONE;
  }

  // Each has their own iPhone, and what it sees is what they see. The owner says who comes into the cloud copy at all.
  if (what === "phones") return { phones: phones.all(owner ? undefined : me).map(seenBy(shared)), waits: phones.waits(me) };
  if (what === "phone-code") return box.newCode(me);
  if (what === "phone-hide") {
    phones.hide(me);
    return DONE;
  }
  if (what === "phone-out") {
    phones.remove(said.number("phone"), owner ? undefined : me);
    return DONE;
  }

  const project = said.text("project");
  if (OWNERS.includes(what) && !owner) throw new Refused("Only the one who shares the project can do that.");
  if (what === "share") {
    if (people.shared(project) === undefined && box.isBehind(project)) return { behind: [] };
    box.atOnce(() => shared.share(project, said.text("name"), said.text("as")));
    return DONE;
  }
  if (!people.isIn(project, me)) throw new Refused("You aren't in this project any more.");

  switch (what) {
    case "unshare":
      box.atOnce(() => shared.unshare(project));
      // The project is only the owner's again.
      box.again();
      return DONE;
    case "invite":
      return people.invite(project);
    case "take-back":
      people.takeBack(project, said.number("id"));
      return DONE;
    case "remove":
      box.atOnce(() => shared.leave(project, said.number("person")));
      return DONE;
    case "git":
      people.doesGit(project, said.number("person"), said.yes("does"));
      return DONE;
    case "leave":
      box.atOnce(() => shared.leave(project, me));
      return DONE;
    case "start":
      return locks.start(project, said.text("plan"), me, said.perhaps("from", said.number));
    case "back":
      locks.back(project, said.text("plan"), me);
      return DONE;
    case "room":
      return box.room(said.numbers("sizes"));
    case "links":
      return shared.links(project, said.texts("paths"));
    case "change": {
      const [set, gone] = [said.edits("set"), said.edits("gone")];
      await box.haveCome(set.flatMap(({ key }) => key ?? []));
      const answer = box.atOnce(() => shared.change(project, me, set, gone));
      if ("numbers" in answer) box.changed();
      return answer;
    }
    default:
      return undefined;
  }
}
