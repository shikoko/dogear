// What the windows ask the app about test cases. The shapes match cases.rs, case_results.rs and case_page.rs.
import { invoke } from "@tauri-apps/api/core";
import type { Plan, Step } from "./planApi";

/** Where a test case stands, from how it went. */
export type CaseState = "again" | "failed" | "never" | "passed";

/** One time that it was tested. */
export interface Tested {
  passed: boolean;
  /** The app's version then. */
  version: string;
  at: string;
  /** The name of the plan it was tested with. */
  plan: string;
  /** Who tested it, by their number in a shared project. */
  by?: number;
  /** The ids of the notes made on the way. */
  notes?: string[];
  /** The steps that were wrong, with what was said about them. */
  wrong?: { step: string; text: string }[];
  /** Why it was tested again. */
  why?: string;
}

/** Something to test again and again, for good. */
export interface Case {
  project: string;
  /** What plans and pages know it by. It never changes. */
  name: string;
  title: string;
  /** In the project's own words: "Quest", "Interaction". */
  type: string;
  /** The part of the app, as the notes have it. */
  part: string;
  /** The person or place it's about, if it is. */
  about: string;
  /** The names of the pages of the wiki that it belongs to. */
  pages: string[];
  /** What it says over its steps. */
  text: string;
  steps: Step[];
  state: CaseState;
  /** Why it has to be tested again. */
  why: string;
  /** You or Claude said that it has to be. Otherwise it's because what was wrong is fixed. */
  marked: boolean;
  /** The last time it was fine. Null if it never was. */
  worked: { version: string; at: string } | null;
  /** Every time it was tested, the newest first. */
  results: Tested[];
  /** The labels that you chose yourself, which Claude leaves as they are. */
  yours: string[];
  /** An AI took it out. What's known about it stays. */
  archived: boolean;
  unreadable: string;
}

type Which = Pick<Case, "project" | "name">;

/** Every test case of every project, by their titles. */
export const cases = () => invoke<Case[]>("cases");
/** Makes a test plan of these, for the version that's running, and gives it. They're all from one project. */
export const startCases = (project: string, names: string[]) => invoke<Plan>("start_cases", { project, names });
/** Your own labels. Empty takes one away. */
export const labelCase = ({ project, name }: Which, labels: { type?: string; part?: string; about?: string; pages?: string[] }) =>
  invoke<void>("label_case", { project, name, labels });
/** It has to be tested again, and why. Without a reason it hasn't any more. */
export const testCaseAgain = ({ project, name }: Which, why: string) => invoke<void>("test_case_again", { project, name, why });
export const putCaseBack = ({ project, name }: Which) => invoke<void>("put_case_back", { project, name });
export const deleteCase = ({ project, name }: Which) => invoke<void>("delete_case", { project, name });
