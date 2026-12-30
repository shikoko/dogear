import { expect, it } from "vitest";
import type { Picture } from "../planApi";
import { part, step } from "../testPlan";
import { numbersOf } from "./numbers";
import { keyAt, linesOf, wordsOf } from "./plans";
import { afterOf, shotsAt, toTake, wordsAt } from "./shots";

const picture = (words = "") => part("picture", words);
const RATE = [
  part("do", "go to the square"),
  part("there", "", ["go square"]),
  part("do", "make it rain", ["weather rain"]),
  picture(),
  part("do", "stop the rain", ["weather clear"]),
  picture(),
  picture("the puddles"),
  part("see", "it's as fast"),
];
const rate = step("Compare the frame rate", { parts: RATE });
const all = numbersOf("Lantern", rate, null, []);
const taken = (after: number, did = "", words = ""): Picture => ({ name: `${after}${did}${words}.png`, file: "", small: "", after, did, words });

it("gives a picture to take a number of its own, in the line it's of", () => {
  expect(all.map(({ text, picture }) => picture ?? text)).toEqual(["go square", "weather rain", true, "weather clear", true, true]);
  expect(RATE.filter((it) => it.what === "picture").map((it) => keyAt(rate, it))).toEqual([3, 5, 6]);
  // One that says what it's of has a line of its own.
  expect(linesOf(rate).map((line) => line.length)).toEqual([2, 2, 2, 1, 1]);
  expect(wordsOf(step("", { parts: [picture()] }))).toBe("Take picture");
});

it("keeps what a picture is of, in the plan's words", () => {
  expect(wordsAt(rate)).toEqual(["Go to the square", "Make it rain", "Make it rain", "Stop the rain", "Stop the rain", "The puddles"]);
  expect(afterOf(rate, all, 2)).toEqual({ number: 2, did: "weather rain", words: "Make it rain" });
  expect(afterOf(rate, all, 6)).toEqual({ number: 6, did: "", words: "The puddles" });
  expect(afterOf(rate, all, 0)).toEqual({ number: 0, did: "", words: "At the start" });
  expect(afterOf(step("Look around"), [], 0)).toEqual({ number: 0, did: "", words: "" });
  // The command that goes to a place isn't something to read.
  expect(wordsAt(step("Look down the well", { commands: ["moon full"], parts: [part("there", "", ["go 1 2 3"]), part("do", "", ["day"])] }))).toEqual(["", "Look down the well", ""]);
});

it("finds what a picture was taken after, also when the step has changed since", () => {
  const rain = taken(2, "weather rain", "Make it rain");
  const [start, dry, puddles, gone] = [taken(0, "", "At the start"), taken(1, "weather clear", "Stop the rain"), taken(9, "", "The puddles"), taken(2, "snow", "Make it snow")];
  expect(shotsAt(rate, all, [start, rain, dry, rain, puddles, gone])).toEqual([[start, gone], [], [rain, rain], [], [dry], [], [puddles]]);
  expect(shotsAt(step("Look around"), [], [start])).toEqual([[start]]);
});

it("takes the pictures that the plan asks for after what you did, and then more of that", () => {
  const with_ = (...keys: number[]) => shotsAt(rate, all, keys.map((key) => { const { number, ...rest } = afterOf(rate, all, key); return { ...taken(number), ...rest }; }));
  expect(toTake(all, 0, with_())).toBe(0);
  expect(toTake(all, 1, with_())).toBe(1);
  expect(toTake(all, 2, with_())).toBe(3);
  expect(toTake(all, 3, with_(3))).toBe(3);
  expect(toTake(all, 2, with_(3))).toBe(2);
  expect([toTake(all, 4, with_()), toTake(all, 5, with_(5)), toTake(all, 6, with_(5, 6))]).toEqual([5, 6, 6]);
});
