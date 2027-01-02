// A test run for the tests, as the app gives it.
import type { RanStep, TestRun } from "./testRunApi";

export const ran = (step: string, rest: Partial<RanStep> = {}): RanStep => ({ step, film: `${step}.mp4`, picture: `${step}.jpg`, seconds: 7.6, commands: [], lines: 0, wrong: 0, errors: [], ...rest });

export const testRun = (steps: RanStep[], rest: Partial<TestRun> = {}): TestRun => ({ at: "2026-12-24T12:00:00Z", ended: "2026-12-24T12:02:00Z", version: "0.5.2", on: steps.at(-1)?.step ?? "", steps, folder: "/rain.run", ...rest });
