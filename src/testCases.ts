// What the tests of the test cases begin with.
import type { Case, Tested } from "./caseApi";
import { step } from "./testPlan";

export const passed = (version: string, at: string, rest: Partial<Tested> = {}): Tested => ({ passed: true, version, at, plan: `v${version}`, ...rest });
export const failed = (version: string, at: string, rest: Partial<Tested> = {}): Tested => ({ passed: false, version, at, plan: `v${version}`, wrong: [{ step: "Look up", text: "It's dark" }], ...rest });

/** A test case of Lantern, as it stands after these results, the newest first. */
export function testCase(name: string, rest: Partial<Case> = {}): Case {
  const results = rest.results ?? [];
  const worked = results.find((it) => it.passed);
  return {
    project: "Lantern",
    name,
    title: name,
    type: "Quest",
    part: "Town",
    about: "",
    pages: [],
    text: "",
    steps: [step("Look up")],
    state: results[0] ? (results[0].passed ? "passed" : "failed") : "never",
    why: "",
    marked: false,
    worked: worked ? { version: worked.version, at: worked.at } : null,
    results,
    yours: [],
    archived: false,
    unreadable: "",
    ...rest,
  };
}
