// Dogear's own code (src-tauri/cloud), which answers an AI's message as it would on your computer, and what your iPhone asks.
// It sees the notes as files in a folder, so they're put in one that's only in memory, and what it changed is read back from
// there.
import { ConsoleStdout, Directory, File, type Inode, OpenFile, PreopenDirectory, WASI } from "@bjorn3/browser_wasi_shim";
import dogear from "./dogear.wasm";
import type { Pieces } from "./sent";

export interface Kept {
  text: string;
  /** When it was changed, in milliseconds. */
  at: number;
}

export type Wanted = { put: "link" | "picture"; path: string } | { put: "room"; name: string; size: number };

/** Something for the PC to do too (src-tauri/notes/src/done.rs). */
export interface Did {
  did: string;
  project: string;
}

export interface Reply {
  answer: unknown;
  wanted: Wanted[];
  done: Did[];
  /** A wait that can end by itself soon, without anything else happening here. */
  soon: boolean;
}

export interface Question {
  message: unknown;
  code: string;
  fresh: string;
  files: Record<string, number>;
  coming: Record<string, number>;
}

/** What a phone asks (src-tauri/notes/src/phone.rs), and the answer. */
export interface PhoneQuestion {
  phone: { project: string; what: string };
}

export interface PhoneReply {
  answer: { problem?: string };
  done: Did[];
}

export interface Ran<Of = Reply> {
  reply: Of;
  /** The files with words that are new or different, by their path. */
  texts: Map<string, string>;
  /** The files an AI had sent that are in a note now: the path there, and the name it was sent as. */
  taken: Map<string, string>;
  /** The files that have another name now, by the one they had. */
  moved: Map<string, string>;
}

/** Where the times are in what a program hears about a file, by the rules of WASI. */
const TIMES = 40;

/**
 * The library's files have no time, and Dogear asks which plan is the newest and when a note came. One that's made here is
 * never asked about.
 */
class Dated extends File {
  constructor(data: Uint8Array, readonly at: number) {
    super(data);
  }

  stat() {
    const about = super.stat();
    about.mtim = BigInt(this.at) * 1_000_000n;
    const write = about.write_bytes.bind(about);
    about.write_bytes = (view, start) => {
      write(view, start);
      // The library puts the times in the wrong places (0.4.2), so that they're another time altogether.
      [about.atim, about.mtim, about.ctim].forEach((time, at) => view.setBigUint64(start + TIMES + at * 8, time, true));
    };
    return about;
  }
}

/** One that an AI sent. */
class Sent extends Dated {
  constructor(pieces: Pieces) {
    super(new Uint8Array(), Date.now());
    // The library only asks how long it is, and for slices of it. Dogear never writes in one.
    this.data = pieces as unknown as Uint8Array;
  }
}

/** Puts something in the folder, making the folders it's in. */
function put(root: Directory, path: string, inode: Inode) {
  const parts = path.split("/");
  const name = parts.pop() ?? "";
  let folder = root;
  for (const part of parts) {
    let next = folder.contents.get(part);
    if (!(next instanceof Directory)) folder.contents.set(part, (next = new Directory(new Map())));
    folder = next as Directory;
  }
  folder.contents.set(name, inode);
}

function* filesIn(folder: Directory, path = ""): Generator<[string, File]> {
  for (const [name, inode] of folder.contents) {
    if (inode instanceof Directory) yield* filesIn(inode, `${path}${name}/`);
    else if (inode instanceof File) yield [path + name, inode];
  }
}

/** What the AIs wait for. Only the server has it, and Dogear never sees it. */
export const WAITS = ".waits.json";

/** Dogear writes a note's page and how to write a plan for AIs that read the files. Here nobody can. */
const WORDS = [
  /(^|\/)note\.json$/,
  /\/films\/[^/]+\/film\.json$/,
  /\/(pages|cases)\/[^/.]+\.(md|json)$/,
  /\/pages\/\.seen\.json$/,
  /\/plans\/([^/]+\.(md|json)|[^/]+\.earlier\/\d+\.md)$/,
];
const isKept = (path: string) =>
  path === WAITS || (WORDS.some((words) => words.test(path)) && !path.endsWith("/how-to-write-one.md"));

export function run(texts: Map<string, Kept>, sent: Map<string, Pieces>, question: Question): Ran;
/** `files` are the ones that it may give other names. It only sees that they're there. */
export function run(texts: Map<string, Kept>, sent: Map<string, Pieces>, question: PhoneQuestion, files: string[]): Ran<PhoneReply>;
export function run(texts: Map<string, Kept>, sent: Map<string, Pieces>, question: Question | PhoneQuestion, files: string[] = []) {
  const notes = new Directory(new Map());
  const uploads = new Directory(new Map());
  for (const [path, { text, at }] of texts) put(notes, path, new Dated(new TextEncoder().encode(text), at));
  for (const [name, pieces] of sent) put(uploads, name, new Sent(pieces));
  const names = new Map([...uploads.contents].map(([name, file]) => [file, name]));
  const places = new Map<File, string>(files.map((path) => [new Dated(new Uint8Array(), 0), path]));
  for (const [file, path] of places) put(notes, path, file);

  let said = "";
  let problem = "";
  const [out, err] = [new TextDecoder(), new TextDecoder()];
  const wasi = new WASI([], [], [
    new OpenFile(new File(new TextEncoder().encode(JSON.stringify(question)))),
    new ConsoleStdout((bytes) => void (said += out.decode(bytes, { stream: true }))),
    new ConsoleStdout((bytes) => void (problem += err.decode(bytes, { stream: true }))),
    new PreopenDirectory("/", new Map([["notes", notes], ["sent", uploads]])),
    // Or it writes the notes' names in Cloudflare's log.
  ], { debug: false });
  const program = new WebAssembly.Instance(dogear, { wasi_snapshot_preview1: wasi.wasiImport });
  const ended = wasi.start(program as Parameters<typeof wasi.start>[0]);
  if (ended !== 0) throw new Error(`Dogear's tools stopped (${ended}): ${problem}`);

  const reply = JSON.parse(said) as Reply | PhoneReply;
  const ran: Ran<typeof reply> = { reply, texts: new Map(), taken: new Map(), moved: new Map() };
  for (const [path, file] of filesIn(notes)) {
    const [name, was] = [names.get(file), places.get(file)];
    if (name !== undefined) ran.taken.set(path, name);
    else if (was !== undefined) {
      if (was !== path) ran.moved.set(was, path);
    } else if (isKept(path)) {
      const text = new TextDecoder().decode(file.data);
      if (texts.get(path)?.text !== text) ran.texts.set(path, text);
    }
  }
  return ran;
}
