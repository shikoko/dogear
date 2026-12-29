import { describe, expect, it } from "vitest";
import type { Member, People, SharedProject } from "../peopleApi";
import type { Answer, Plan } from "../planApi";
import { appOf, labelled, windowsOf } from "./joining";
import { colourOf, doing, everyone, lastHere, onTheirPc, personOf, testersOf } from "./people";

const NOW = new Date("2026-12-29T12:00:00Z").getTime();
const minutesAgo = (minutes: number) => NOW - minutes * 60_000;
const member = (person: number, last = NOW): Member => ({ person, git: false, last, pc: null });
const shared = (project: string, at: string, me: number, people: [string, number][]): SharedProject => ({
  project,
  mine: me === 1,
  at,
  me,
  people: people.map(([name], number) => ({ number: number + 1, name, was: [] })),
  members: people.map(([, last], number) => member(number + 1, last)),
  invited: [],
  waiting: 0,
  left: 0,
  offline: false,
  problem: "",
});

describe("the people in a project", () => {
  it("has the same colour for the same person, and starts over after the last one", () => {
    expect([1, 2, 8, 9, 10].map(colourOf)).toEqual([1, 2, 8, 1, 2]);
  });

  it("says when someone was there last", () => {
    expect(lastHere(member(1, minutesAgo(1)), NOW)).toBe("Here now");
    expect(lastHere(member(1, minutesAgo(3)), NOW)).toBe("Here 3 minutes ago");
  });

  it("says what's on someone's PC, as far as it's known", () => {
    const of = (version: string, branch: string, behind: number | null) => onTheirPc({ version, branch, commit: "", behind }).words;
    expect(of("0.4", "rain", 0)).toBe("Up to date on rain, last ran 0.4");
    expect(of("0.4", "rain", 1)).toBe("1 commit behind on rain, last ran 0.4");
    expect(of("", "rain", null)).toBe("On rain");
    expect(of("0.4", "", null)).toBe("Last ran 0.4");
    expect(onTheirPc(null).words).toBe("");
  });

  it("only says what's on someone's PC on Home if it's older", () => {
    const of = (version: string, behind: number | null) => onTheirPc({ version, branch: "rain", commit: "", behind }).short;
    expect([of("0.4", 3), of("0.4", 1), of("", 3)]).toEqual(["On 0.4, 3 commits behind", "On 0.4, 1 commit behind", "3 commits behind"]);
    expect([of("0.4", 0), of("0.4", null), onTheirPc(null).short]).toEqual(["", "", ""]);
  });

  it("knows who tested a plan, whoever did the most of it first", () => {
    const by = (...people: (number | undefined)[]) =>
      ({ answers: Object.fromEntries(people.map((by, at) => [`step ${at}`, { verdict: "done", by } as Answer])) }) as unknown as Plan;
    expect(testersOf(by(1, 2, 2))).toEqual([2, 1]);
    // Answers from before anyone else came are from the one who shares the project.
    expect(testersOf(by(undefined, undefined, 3))).toEqual([1, 3]);
    expect(testersOf(by())).toEqual([]);
  });

  it("says what the others are doing, whoever is on a plan first", () => {
    const people = shared("Lantern", "", 1, [["Bogdan", NOW], ["Ana", minutesAgo(9)], ["Tom", minutesAgo(5)], ["Eve", minutesAgo(1)]]);
    const steps = [{ key: "one", turn: 1, of: 1 }];
    const on = { title: "Rain", answers: {}, sections: [{ steps }], held: { number: 2, name: "Ana", mine: false, since: NOW, last: NOW, lost: false } } as unknown as Plan;
    expect(doing(people, [on]).map((it) => [it.person.name, it.on?.title])).toEqual([["Ana", "Rain"], ["Eve", undefined], ["Tom", undefined]]);
  });

  it("puts together who you test with, and keeps two people with the same name apart", () => {
    const mine = (project: string, ana: number) => shared(project, "", 1, [["Bogdan", NOW], ["Ana", ana]]);
    const theirs = shared("Paintbox", "https://b", 2, [["Ana", minutesAgo(9)], ["Bogdan", NOW]]);
    const people: People = { called: "Bogdan", canShare: true, projects: [mine("Lantern", minutesAgo(5)), mine("Attic", minutesAgo(2)), theirs], out: [] };
    const all = everyone(people).map(({ person, projects, last }) => [person.name, projects.map((it) => it.project), last]);
    expect(all).toEqual([
      ["Ana", ["Lantern", "Attic"], minutesAgo(2)],
      ["Ana", ["Paintbox"], minutesAgo(9)],
    ]);
    // Someone whose name isn't known here yet.
    expect(personOf(theirs, 7).name).toBe("Somebody");
  });
});

describe("the app of a project that you join", () => {
  const rule = (exe: string, project: string) => ({ exe, project }) as Parameters<typeof appOf>[1][number];
  const open = (exe: string, title: string) => ({ exe, title }) as Parameters<typeof windowsOf>[0][number];
  const nameOf = (project: string) => project;

  it("is the one with the project's name, on the list first", () => {
    const windows = [open("game.exe", "Lantern Town 0.4"), open("notes.exe", "Notes")];
    expect(appOf("Lantern Town", [rule("lantern.exe", "Lantern Town")], windows, nameOf)).toBe("lantern.exe");
    expect(appOf("Lantern Town", [rule("LanternTown-Win64.exe", "Games")], windows, nameOf)).toBe("LanternTown-Win64.exe");
    expect(appOf("Lantern Town", [rule("paint.exe", "Paintbox")], windows, nameOf)).toBe("game.exe");
    expect(appOf("Attic", [], windows, nameOf)).toBe("");
    expect(appOf("!", [], windows, nameOf)).toBe("");
  });

  it("is listed once, and with its program if two have the same name", () => {
    const windows = [open("game.exe", "One"), open("game.exe", "Two"), open("paint.exe", "Three")];
    expect(windowsOf(windows, [rule("paint.exe", "Paintbox")])).toEqual([windows[0]]);
    const all = [{ exe: "a.exe", name: "Town" }, { exe: "b.exe", name: "Town" }, { exe: "c.exe", name: "Attic" }];
    expect(labelled(all).map((it) => it.label)).toEqual(["Town (a.exe)", "Town (b.exe)", "Attic"]);
  });
});
