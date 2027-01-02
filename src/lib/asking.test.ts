import { describe, expect, it } from "vitest";
import { testCase } from "../testCases";
import { noteSteps, plan, step } from "../testPlan";
import { aboutCase, aboutCaseStep, aboutPlan, aboutStep } from "./asking";

const RAIN = plan({ project: "Lantern", name: "feature-rain", title: "Rain", version: "0.4.12", file: "C:\\Dogear\\Lantern\\plans\\feature-rain.md" });
const file = "On my PC the plan is in C:\\Dogear\\Lantern\\plans\\feature-rain.md";

describe("what you paste to Claude to ask about something", () => {
  it("says which step it is, by its id", () => {
    const lamps = { ...step("lamps"), text: "The `lamps` come on" };
    expect(aboutStep(RAIN, lamps, "Step 3 of 12, Walk")).toBe(
      `I have a question about this step of a test plan in Dogear:\n\n"The lamps come on"\nStep 3 of 12, Walk, in "Rain" for 0.4.12\n\n\`read_results\` gives you the step and how it went, with project \`Lantern\`, plan \`feature-rain\` and step \`lamps\`. ${file}\n\n`,
    );
  });

  it("doesn't say a step's words twice", () => {
    const text = aboutStep(RAIN, { ...step("look  at the `rain`"), key: "look at the `rain`", text: "Look  at the `rain`" }, "");
    expect(text).toContain('\n\n"Look  at the `rain`"\nin "Rain" for 0.4.12\n\n');
    expect(text).toContain("plan `feature-rain`, and the words above as `step`.");
  });

  it("gives the key of a step that checks several notes", () => {
    const [first] = noteSteps("Look around", ["1", "2"]);
    expect(aboutStep(RAIN, first!, "Step 1 of 2")).toContain(`and step \`${first!.key}\`.`);
  });

  it("says which plan, test case or step of one it is", () => {
    expect(aboutPlan(RAIN)).toContain('the test plan "Rain" for 0.4.12 in Dogear.\n\n`read_results` gives you the plan and how it went, with project `Lantern` and plan `feature-rain`.');
    const loaf = testCase("loaf", { title: "Buy a loaf", steps: [step("Go in"), step("Pay")] });
    const gives = "`read_case` gives you all of it, with project `Lantern` and case `loaf`.\n\n";
    expect(aboutCase(loaf)).toBe(`I have a question about the test case "Buy a loaf" in Dogear.\n\n${gives}`);
    expect(aboutCaseStep(loaf, loaf.steps[1]!, 2)).toBe(`I have a question about this step of a test case in Dogear:\n\n"Pay"\nStep 2 of 2, in "Buy a loaf"\n\n${gives}`);
  });
});
