import { expect, it } from "vitest";
import { part, step } from "../testPlan";
import { startsOver, sureOf } from "./startsOver";

it("knows what starts something over", () => {
  for (const command of ["mill reset", "Mill  RESET", "quest reset mill"]) expect(startsOver(command), command).toBe(true);
  for (const command of ["mill resets", "presets", "mill", ""]) expect(startsOver(command), command).toBe(false);
});

it("asks in the step's words, or about the one you pressed", () => {
  const sure = "This starts the mill's quest over. Is that fine?";
  expect(sureOf(step("Mill", { sure, commands: ["mill reset", "day 09:00"] }), "mill reset")).toBe(sure);
  expect(sureOf(step("Mill", { sure, commands: ["mill reset", "day 09:00"] }), "day 09:00")).toBe("");
  // Nobody wrote a question, so the step has one about both of them.
  const both = step("Mill", { sure: "`mill reset` and `well reset` reset something in the app. Is that fine?", parts: [part("do", "", ["mill reset"]), part("repeat", "", ["well reset"]), part("check", "yes", ["barn reset"])] });
  expect(sureOf(both, "well reset")).toBe("`well reset` resets something in the app. Is that fine?");
  expect(sureOf(step("Mill", { commands: ["mill reset"] }), "mill reset")).toBe("`mill reset` resets something in the app. Is that fine?");
});
