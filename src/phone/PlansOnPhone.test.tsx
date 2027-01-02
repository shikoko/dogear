import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { part, plan as made, step } from "../testPlan";
import { PlanOnPhone } from "./PlansOnPhone";

test("a step says what its commands are for, also without a button", () => {
  const ring = step("Ring the bell", {
    parts: [
      { ...part("repeat", "", ["bell ring"]), times: 5 },
      { ...part("until", "", ["door is open bakery"]), seconds: 120 },
      part("write", "", ["people where ana"]),
      part("check", "at least 3", ["bell count"]),
    ],
  });
  render(<PlanOnPhone plan={made({ on: ring.key, sections: [{ name: "", about: "", steps: [ring] }] })} notes={[]} onNote={() => {}} />);
  const all = [...document.querySelectorAll(".inside section")].map((it) => [it.querySelector("h3")?.textContent, it.lastElementChild?.textContent]);
  expect(all).toEqual([
    ["Repeat", "bell ring, 5 times"],
    ["Wait until it says yes", "door is open bakery, 2 min at most"],
    ["Write down", "people where ana"],
    ["It should say", "At least 3"],
  ]);
  expect(screen.queryByText("bell count")).toBeNull();
});
