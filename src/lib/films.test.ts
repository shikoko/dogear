import { expect, it, vi } from "vitest";
import type { Listed } from "../api";
import type { Film } from "../filmApi";
import { clock, filmOf, frameFrom, middleOf, momentOf, nextToSee, notesOn, pictureAt, standing } from "./films";

vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => path }));

const film = (name: string, versions: number, rightAt = ""): Film => ({
  project: "Town",
  name,
  folder: "",
  title: name,
  unreadable: "",
  versions: Array.from({ length: versions }, (_, at) => ({ file: `${at + 1}.mp4`, at: "", look: "", frame: 0, rightAt: at === versions - 1 ? rightAt : "" })),
});
const on = (name: string, version: number, seconds: number, project = "Town") =>
  ({ project, id: `${name} ${seconds}`, note: { text: "", film: { name, title: name, version, seconds, frame: 0 } } }) as unknown as Listed;

it("knows which picture is showing, also when its time was rounded", () => {
  for (const rate of [24, 25, 30000 / 1001, 60]) {
    for (let picture = 0; picture < 300; picture++) {
      const [start, middle] = [picture / rate, middleOf(picture, 1 / rate)];
      const rounded = [start, Math.floor(start * 1000) / 1000, Math.ceil(start * 1000) / 1000, middle];
      expect(rounded.map((at) => pictureAt(at, 1 / rate))).toEqual([picture, picture, picture, picture]);
    }
  }
  expect([0.042, 0.041666, 1001 / 24000, 0.034, 0.2].map(frameFrom)).toEqual([1 / 24, 1 / 24, 1001 / 24000, 1 / 30, 0.2]);
});

it("writes a time as you'd read it", () => {
  expect([clock(0), clock(2.041), clock(72.5)]).toEqual(["0.00 s", "2.04 s", "1:12.50"]);
  expect(momentOf({ name: "jump", title: "The dog jumps", version: 2, seconds: 2, frame: 49 })).toBe("The dog jumps, version 2, at 2.00 s");
});

it("knows which films you still have to look at", () => {
  const notes = [on("jump", 1, 3), on("jump", 1, 1), on("rain", 1, 2), on("jump", 1, 2, "Harbour")];
  expect(notesOn(film("jump", 2), notes).map((it) => it.id)).toEqual(["jump 1", "jump 3"]);
  const [first] = notes;
  expect([first && filmOf(first), filmOf({ ...on("x", 1, 1), note: {} } as Listed)]).toEqual(["Town/jump", ""]);
  // A newer version has to be looked at again.
  expect([standing(film("jump", 1), notes), standing(film("jump", 2), notes)]).toEqual(["noted", "look"]);
  const all = [film("jump", 1), film("gate", 1, "2026"), film("snow", 1), { ...film("lost", 0), unreadable: "Gone" }];
  expect(nextToSee(all[0], all, notes)?.name).toBe("snow");
  // Then the one that you made notes on, until you're through with it.
  expect(nextToSee(all[2], all, notes)?.name).toBe("jump");
  const over = all.map((it) => ({ ...it, versions: it.versions.map((one) => ({ ...one, wrongAt: "2026" })) }));
  expect(over.slice(0, 3).map((it) => standing(it, notes))).toEqual(["wrong", "wrong", "wrong"]);
  expect(nextToSee(undefined, over, notes)).toBeUndefined();
});
