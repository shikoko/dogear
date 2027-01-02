import type { Page } from "@playwright/test";
import type { Fixed, Listed, NoteView, Overview, Status } from "../src/api";
import type { Compared } from "../src/api";
import type { Case } from "../src/caseApi";
import type { Film, FilmMoment } from "../src/filmApi";
import type { Mark } from "../src/lib/marks";
import type { After, Answer, Plan, Step } from "../src/planApi";
import type { Runs } from "../src/runApi";
import type { Page as WikiPage } from "../src/wikiApi";
import type { Info } from "../src-tauri/setup/ui/api";

/** What the pages are told. A function here would be lost on its way into the page, so it's all data. */
export interface Answers {
  /** Which window the page is in. */
  label: "notebook" | "note" | "strip" | "setup";
  overview?: Overview;
  notes?: Listed[];
  fixed?: Fixed[];
  noteBox?: NoteView;
  /** The first one is what the note box shows, if it shows a step. */
  plans?: Plan[];
  films?: Film[];
  wiki?: WikiPage[];
  cases?: Case[];
  /** Files that there are, by their names, as the page can load them. Every other one is a grey picture. */
  files?: Record<string, string>;
  /** What the app says to a step's check, by its command. */
  says?: Record<string, string>;
  /** How the plans' commands went. */
  runs?: Runs;
  /** Every line a command printed. */
  printed?: string[];
  info?: Info;
  /** What you say to the note box. */
  said?: string;
  /** Commands that fail, and what they say. */
  fails?: Record<string, string>;
  /** Commands that never come back, to look at the progress. */
  hangs?: string[];
  others?: Record<string, unknown>;
}

/** The commands the page sent, in order: "close_note", and what it sent with it. */
export const sent = (page: Page) => page.evaluate(() => (window as unknown as { sent: [string, unknown][] }).sent);

export async function openPage(page: Page, answers: Answers) {
  await page.addInitScript(standIn, answers);
  await page.goto(answers.label === "setup" ? "http://localhost:4174" : "http://localhost:4173");
}

/** Takes the place of Tauri in the page. It runs there, so it can't use anything from this file. */
function standIn(answers: Answers) {
  const listeners: Record<string, number[]> = {};
  const callbacks = new Map<number, (event: unknown) => void>();
  const sent: [string, unknown][] = [];
  const notes = answers.notes ?? [];

  const plans = answers.plans ?? [];
  const box = answers.noteBox;
  if (box?.plan) box.plan = plans[0] ?? box.plan;

  /** What the app does with a plan. */
  function plan(command: string, args: Record<string, unknown>): unknown {
    const found = plans.find((it) => it.name === args.name) ?? plans[0];
    const key = String(args.key);
    if (command === "plans") return structuredClone(plans);
    if (command === "plan_guide") return "C:\\guide.md";
    if (command === "plan_results") return { name: found?.name, text: "How it went", notes: [] };
    if (command === "write_on_step" && box) [box.plan, box.back, box.step, box.wrong] = [null, true, "Step 1 of 5", true];
    if (command === "back_to_step" && box) box.plan = found ?? null;
    if (command === "go_to_step" && found) {
      const first = found.sections.flatMap((section) => section.steps).find((it) => !found.answers[it.key] && !(it.git && found.forGit.length))?.key ?? "";
      [found.on, found.begun] = [key || first, found.begun || key !== ""];
    }
    if (command === "told_results" && found) for (const answer of Object.values(found.answers)) answer.told = true;
    if (command === "put_plan_back" && found) found.archived = false;
    if (command === "end_plan" && found) [found.ended, found.on] = [args.end === true, args.end ? "" : (found.sections[0]?.steps[0]?.key ?? "")];
    if ((command === "answer_step" || command === "wrong_at_step" || command === "wrong_as_noted") && found) {
      const noted = notes.filter((it) => found.noted[key]?.includes(it.id)).map((it) => it.note.text);
      const said = command === "wrong_at_step" ? { verdict: "wrong", text: args.text } : { verdict: "wrong", text: noted.join("\n") };
      const answer = command === "answer_step" ? args.answer : said;
      const keys = (args.keys as string[] | undefined) ?? [key];
      for (const one of keys) {
        delete found.before[one];
        if (answer) found.answers[one] = answer as Answer;
        else delete found.answers[one];
      }
      const steps = found.sections.flatMap((section) => section.steps);
      const left = ({ key, only }: Step) => !found.answers[key] && (!only || found.answers[only.step]?.text === (only.yes ? "Yes" : "No"));
      const at = steps.findIndex((it) => it.key === keys.at(-1));
      const its = steps.filter((it) => it.of > 1 && it.text === steps[at]?.text);
      const after = [...its, ...steps.slice(at + 1)].find(left) ?? steps.find(left);
      if (args.goOn !== false) found.on = after?.key ?? "";
    }
    if (command === "take_picture" && found) {
      const { number, did, words } = args.after as After;
      const name = `${Object.values(found.pictures).flat().length + 1}.png`;
      (found.pictures[key] ??= []).push({ name, file: `C:\\${name}`, small: `C:\\${name}.small.jpg`, after: number, did, words });
    }
    if (command === "delete_picture" && found) for (const [at, all] of Object.entries(found.pictures)) found.pictures[at] = all.filter((it) => it.name !== args.picture);
    if (command === "start_plan" && found) found.held = { number: 1, name: "Bogdan", mine: true, since: Date.now(), last: Date.now(), lost: false };
    if (command === "set_testers" && found) {
      const [who, all] = [String(args.testers), found.sections.flatMap((section) => section.steps).length];
      const names = [2, 3].map((number) => ({ number, name: number === 2 ? "Ana" : "Tom" }));
      const one = names.find((it) => String(it.number) === who) ?? { number: 1, name: "Bogdan" };
      found.testers = who === "anyone" || who === "everyone" ? { who } : { who: "one", ...one };
      const others = names.map((it) => ({ ...it, answers: {}, left: all, of: all, asked: true }));
      found.each = who === "everyone" ? { others, asked: true, apart: [], chosen: {} } : null;
    }
    if (command === "choose_answer" && found?.each) found.each.chosen[key] = { person: Number(args.person), by: 1, at: new Date().toISOString() };
    if (command === "hand_back" && found) found.held = null;
    if (command === "next_in_box" && box) box.plan = plans.find((it) => !it.held || it.held.mine) ?? null;
    if (command === "plan_after") return structuredClone(plans.find((it) => it !== found && it.on && !it.notReady) ?? null);
    if (command === "go_on_in_box" && box) box.plan = found ?? null;
    tell(command.endsWith("on_step") || command.endsWith("in_box") || command === "back_to_step" ? "note-box" : "changed");
    return command === "add_plan" ? found : command === "start_plan" ? true : null;
  }
  const films = answers.films ?? [];
  /** What the app does with a preview film. */
  function film(command: string, args: Record<string, unknown>): unknown {
    if (command === "films") return structuredClone(films);
    const found = films.find((it) => it.name === args.name);
    const version = found?.versions[Number(args.version) - 1];
    if (command === "answer_film" && version) {
      const at = (answer: string) => (args.answer === answer ? new Date().toISOString() : "");
      [version.rightAt, version.wrongAt] = [at("right"), at("wrong")];
    }
    if (command === "delete_film" && found) films.splice(films.indexOf(found), 1);
    if (command === "note_on_film" && found) {
      const moment = { ...(args.moment as FilmMoment), name: found.name, title: found.title };
      const note = { ...(notes[0]?.note as Listed["note"]), text: String(args.text), status: "new" as const, film: moment, marks: args.marks as Mark[] };
      notes.unshift({ project: found.project, id: `on-film-${notes.length}`, folder: "C:\\n", note, unreadable: "" });
    }
    if (command !== "keep_film_frame") tell("changed");
    return null;
  }

  /** What the app does with a page of the wiki. */
  function wiki(command: string, args: Record<string, unknown>): unknown {
    const pages = answers.wiki ?? [];
    if (command === "pages") return structuredClone(pages);
    const found = pages.find((it) => it.name === args.name);
    if (command === "open_page" && found) [found.isNew, found.news] = [false, []];
    if (command === "test_page") return structuredClone(plans[0]);
    if (command === "note_on_page") notes.unshift({ ...structuredClone(notes[0]!), id: `on-page-${notes.length}`, note: { ...notes[0]!.note, text: String(args.text), status: "new", page: found?.name ?? "" } });
    const note = notes.find((it) => it.id === args.id)?.note;
    if (command === "put_on_page" && note) note.page = String(args.name);
    if (command === "choose_page" && box) box.choosing = args.choosing === true;
    if (command === "note_is_about" && box) [box.page, box.pageTitle, box.choosing] = [String(args.name), found?.title ?? "", false];
    if (/^(turn_page|page_in_notebook)$/.test(command)) return null;
    tell(command === "choose_page" || command === "note_is_about" ? "note-box" : "changed");
    return null;
  }

  /** What the app does with a test case. */
  function testCase(command: string, args: Record<string, unknown>): unknown {
    const cases = answers.cases ?? [];
    if (command === "cases") return structuredClone(cases);
    const at = cases.findIndex((it) => it.name === args.name);
    const found = cases[at];
    if (command === "start_cases") return structuredClone(plans[0]);
    if (command === "label_case" && found) Object.assign(found, args.labels);
    if (command === "test_case_again" && found) Object.assign(found, { why: args.why, marked: !!args.why, state: args.why ? "again" : found.results[0]?.passed ? "passed" : "failed" });
    if (command === "put_case_back" && found) found.archived = false;
    if (command === "delete_case") cases.splice(at, 1);
    tell("changed");
    return null;
  }

  /** What the app does with a step's check. */
  function compare({ command, should, at }: { command?: string; should?: string; at?: { plan: string; step: string } }): Compared {
    const said = answers.says?.[String(command)];
    if (said === undefined) return { refused: "Lantern couldn't run it: You're in the main menu.", said: "", right: false };
    const right = said === should;
    const plan = plans.find((it) => it.name === at?.plan);
    if (plan && at) plan.checked = { ...plan.checked, [at.step]: [{ command: String(command), should: String(should), said, right }] };
    changed();
    return { refused: null, said, right };
  }

  /** What the app does with a test run. It stays at its first step until you stop it. */
  function testRun(command: string, args: Record<string, unknown>): null {
    const found = plans.find((it) => it.name === args.name);
    const only = typeof args.step === "string" ? args.step : undefined;
    const [first] = found?.sections.flatMap((section) => section.steps) ?? [];
    if (command === "start_test_run" && found) found.run = { at: new Date().toISOString(), ended: "", version: found.version, on: only ?? first?.key ?? "", ...(only && { of: [only], part: true }), steps: [], folder: "C:\\run" };
    for (const { run } of plans) if (command === "stop_test_run" && run && !run.ended) [run.ended, run.cut] = [new Date().toISOString(), "stopped"];
    changed();
    return null;
  }

  /** What the app does with a plan's commands. One you run is still running until you stop it. */
  function run(command: string, args: Record<string, unknown>): unknown {
    const runs = answers.runs;
    if (command === "printed") return (answers.printed ?? []).slice(Number(args.from) - 1);
    if (command === "run_in_words") return "How it went";
    if (!runs || command === "runs") return structuredClone(runs);
    if (command === "use_folder") runs.folder = String(args.folder);
    if (command === "run_command") {
      const [step, text] = [String(args.key), String(args.command)];
      const at = new Date().toISOString();
      runs.runs = runs.runs.filter((it) => it.step !== step || it.command !== text);
      const number = Math.max(0, ...runs.runs.map((it) => it.number)) + 1;
      runs.runs.push({ number, step, command: text, state: "running", at, seconds: 0, lines: 0, errors: [], excerpt: [] });
      [runs.running, runs.heard] = [text, at];
    }
    if (command === "stop_command") {
      for (const it of runs.runs) if (it.state === "running") it.state = "stopped";
      runs.running = "";
    }
    tell("run");
    return null;
  }
  const RUNS = /^(runs|printed|open_printed|run_in_words|run_command|stop_command|use_folder|choose_folder)$/;
  const PLANS = /^(plans|(add|delete|start)_plan|hand_back|(next|go_on|try_again)_in_box|plan_after|plan_(guide|results)|told_results|end_plan|put_plan_back|set_testers|choose_answer|(take|delete)_picture|(answer|wrong_at|go_to|write_on|back_to)_step|wrong_as_noted)$/;

  const WIKI = /^(pages|(open|delete|turn|choose|test)_page|put_page_back|(note|put)_on_page|page_in_notebook|note_is_about)$/;
  const CASES = /^(cases|start_cases|label_case|test_case_again|put_case_back|delete_case)$/;
  const FILMS = /^(films|(answer|delete|note_on)_film|keep_film_frame|open_film_folder)$/;

  function tell(event: string, payload: unknown = null) {
    for (const id of listeners[event] ?? []) callbacks.get(id)?.({ event, id, payload });
  }
  /** What the program that listens tells. */
  let talk = 0;
  function hear(command: string, args: Record<string, unknown>) {
    if (command === "listen_to_me") {
      talk = Number(args.number);
      tell("talk", { told: "listening", number: talk, microphone: "Microphone" });
      for (const loud of [0.1, 0.4, 0.9, 1, 0.7, 0.2, 0, 0.6, 0.8, 0.3]) tell("talk", { told: "loud", number: talk, loud });
    }
    if (command === "write_it_down") tell("talk", { told: "said", number: talk, text: answers.said ?? "" });
  }
  function changed() {
    tell("changed");
  }
  function move(args: { id?: string }, status: Status) {
    const found = notes.find((it) => it.id === args.id);
    if (found) found.note.status = status;
    changed();
  }

  /** What the app does when you change a note. */
  function rewrite(command: string, { id, text, at }: { id?: string; text?: string; at?: number }) {
    const note = notes.find((it) => it.id === id)?.note;
    if (!note || text === undefined) return;
    const added = note.added ?? [];
    if (command === "edit_note") note.text = text;
    if (command === "add_to_note") note.added = [...added, { text, at: "2026-12-24T10:05:00+00:00" }];
    if (command === "edit_added") note.added = added.map((it, index) => (index === at ? { ...it, text } : it)).filter((it) => it.text);
    note.unread = note.status === "claude";
    changed();
  }

  /** What the app does when you say what notes are about. */
  function relabel(command: string, args: Record<string, unknown>) {
    for (const { project, id, note } of notes) {
      if (project !== args.project) continue;
      if (command === "rename_part" && note.part === args.from) note.part = String(args.to);
      if (command === "label_note" && id === args.id) Object.assign(note, { kind: args.kind, part: args.part, yourLabels: true });
    }
    changed();
  }

  async function invoke(command: string, args: Record<string, unknown> = {}): Promise<unknown> {
    if (command === "plugin:event|listen") {
      (listeners[String(args.event)] ??= []).push(Number(args.handler));
      return args.handler;
    }
    if (command === "plugin:window|is_maximized") return false;
    if (command.startsWith("plugin:event|")) return null;
    sent.push([command, args]);
    if (answers.hangs?.includes(command)) return new Promise(() => {});
    const failure = answers.fails?.[command];
    if (failure) throw failure;
    // An invitation is answered once.
    if (answers.others?.invitation && /^(join_project|not_now)$/.test(command)) answers.others.invitation = null;
    if (answers.others && command in answers.others) return answers.others[command];
    if (command === "run_live") return null;
    if (command === "overview") return answers.overview;
    if (command === "bring_story_back" || command === "leave_story") {
      if (answers.overview) answers.overview.storiesAside = [];
      return changed();
    }
    if (command === "notes") return structuredClone(notes);
    if (command === "fixed_notes") return answers.fixed ?? [];
    if (PLANS.test(command)) return plan(command, args);
    if (RUNS.test(command)) return run(command, args);
    if (FILMS.test(command)) return film(command, args);
    if (WIKI.test(command)) return wiki(command, args);
    if (CASES.test(command)) return testCase(command, args);
    if (/^(listen_to_me|write_it_down)$/.test(command)) hear(command, args);
    if (command === "check_in_app") return compare(args);
    if (/^(start|stop)_test_run$/.test(command)) return testRun(command, args);
    if (command === "note_box") return structuredClone(box);
    if (command === "switch_about" && box) {
      box.aside = !box.aside;
      tell("note-box");
    }
    if (command === "info") return answers.info;
    if (command === "check_folder") return { ok: true, problem: null };
    if (command === "running") return false;
    if (command === "given_to_claude" || command === "send_back") move(args, "claude");
    if (/^(edit_note|add_to_note|edit_added)$/.test(command)) rewrite(command, args);
    if (command === "label_note" || command === "rename_part") relabel(command, args);
    if (command === "same_here") {
      const note = notes.find((it) => it.id === args.id)?.note;
      if (note) note.also = args.saw ? [{ by: 1, at: "2026-12-24T10:05:00+00:00" }] : [];
      changed();
    }
    if (command === "close_note") move(args, "fixed");
    if (command === "check_again") move(args, "check");
    return null;
  }

  let last = 0;
  Object.assign(window, {
    sent,
    tell,
    __TAURI_EVENT_PLUGIN_INTERNALS__: { unregisterListener: () => {} },
    __TAURI_INTERNALS__: {
      invoke,
      metadata: { currentWindow: { label: answers.label }, currentWebview: { label: answers.label } },
      transformCallback: (callback: (event: unknown) => void) => {
        callbacks.set(++last, callback);
        return last;
      },
      unregisterCallback: (id: number) => callbacks.delete(id),
      // Every picture is a grey one, as there are no files behind the page.
      convertFileSrc: (path: string) =>
        answers.files?.[path.split(/[\\/]/).at(-1) ?? ""] ?? "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='16' height='9'/>",
    },
  });
}

/** Text that's cut off without the "…" that says so, and anything that makes the page itself scroll sideways. */
export function cutOff(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const found: string[] = [];
    const canvas = document.createElement("canvas").getContext("2d")!;
    if (document.documentElement.scrollWidth > window.innerWidth) found.push("The page is wider than its window");
    for (const element of document.querySelectorAll<HTMLElement>("body *")) {
      const text = [...element.childNodes].some((node) => node.nodeType === Node.TEXT_NODE && node.textContent?.trim());
      const style = getComputedStyle(element);
      if (!text || style.visibility === "hidden" || element.offsetWidth === 0) continue;
      const box = element.getBoundingClientRect();
      const said = style.textOverflow === "ellipsis" || style.webkitLineClamp !== "none";
      const over = element.scrollWidth > element.clientWidth + 1 && style.display !== "inline" && !said;
      if (over || box.right > window.innerWidth + 1 || losesItsTails(element, style)) found.push(`"${element.textContent?.trim().slice(0, 60)}"`);
    }
    return found;

    /** The tails of letters like g, or their tops, are outside of what hides the rest. */
    function losesItsTails(element: HTMLElement, style: CSSStyleDeclaration) {
      let hides: HTMLElement | null = element;
      while (hides && getComputedStyle(hides).overflowY === "visible") hides = hides.parentElement;
      // What scrolls hides whatever is past its edge.
      if (!hides || !["hidden", "clip"].includes(getComputedStyle(hides).overflowY)) return false;
      const edge = hides.getBoundingClientRect();
      canvas.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
      const range = document.createRange();
      range.selectNodeContents(element);
      const small = style.textTransform !== "uppercase" && /[a-z]/.test(element.textContent ?? "");
      const { fontBoundingBoxAscent, actualBoundingBoxAscent, actualBoundingBoxDescent } = canvas.measureText(small ? "Hg" : "H");
      return [...range.getClientRects()].some((line) => {
        const baseline = line.top + fontBoundingBoxAscent;
        const inside = baseline > edge.top && baseline < edge.bottom;
        return inside && (baseline + actualBoundingBoxDescent > edge.bottom + 0.5 || baseline - actualBoundingBoxAscent < edge.top - 0.5);
      });
    }
  });
}
