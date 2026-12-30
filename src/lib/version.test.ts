import { expect, it } from "vitest";
import type { Listed } from "../api";
import { forClaude } from "./notes";
import { isOlder, isOther, running } from "./version";

it("knows which version is older, when they're numbers", () => {
  for (const [one, other] of [["1.4", "1.5"], ["1.9.9", "1.10"], ["v0.4.11", "0.4.12"], ["1", "1.0.1"], ["0.5.66", "0.5.66.28"], ["7", "12"]] as const) {
    expect([isOlder(one, other), isOlder(other, one)], `${one} and ${other}`).toEqual([true, false]);
  }
  expect([isOlder("1.4", "1.4.0"), isOlder("V1.4", "1.4"), isOlder("Rainy", "rainy ")]).toEqual([false, false, false]);
});

it("doesn't guess about any others", () => {
  for (const other of ["1.5-beta.2", "rainy", "2026.12.24 night", ""]) {
    expect([isOlder("1.4", other), isOlder(other, "1.4")], other).toEqual([undefined, undefined]);
  }
});

it("knows another version from a newer build of the same one", () => {
  const same = [["1.4", "1.4"], ["V1.4", "1.4"], ["1.4", "1.4.0"], ["0.5.66.28", "0.5.66"], ["Rainy", "rainy "], ["", "1.4"], ["1.4", ""]] as const;
  for (const [yours, wanted] of same) expect(isOther(yours, wanted), `${yours} for ${wanted}`).toBe(false);
  const other = [["1.5", "1.4"], ["1.3", "1.4"], ["0.5.66", "0.5.66.28"], ["0.5.66.29", "0.5.66.28"], ["1.4-beta.2", "1.4"], ["rainy", "sunny"]] as const;
  for (const [yours, wanted] of other) expect(isOther(yours, wanted), `${yours} for ${wanted}`).toBe(true);
});

it("says whether you're running the fix", () => {
  const listed = (fixVersion?: string) => ({ project: "Lantern", note: { fixVersion } }) as Listed;
  const on = (...versions: string[]) => versions.map((version) => ({ project: "Lantern", version }));
  expect(running(listed("1.5"), on("1.4"))).toEqual({ versions: "1.4", older: true, other: true });
  expect(running(listed("1.5"), on("1.5")).older).toBe(false);
  expect(running(listed("1.5"), on("1.4", "1.6"))).toEqual({ versions: "1.4 and 1.6", older: false, other: true });
  expect(running(listed("1.5"), on("1.4", "1.5.2")).other).toBe(false);
  expect(running(listed("1.5"), on("1.4", "1.3"))).toEqual({ versions: "1.4 and 1.3", older: true, other: true });
  expect(running(listed("rainy"), on("sunny"))).toEqual({ versions: "sunny", older: undefined, other: true });
  expect(running(listed(), on("1.4")).older).toBeUndefined();
  expect(running(listed("1.5"), [{ project: "Garden", version: "1.4" }])).toEqual({ versions: "", older: undefined, other: false });
});

it("tells Claude which version you saw it in", () => {
  const copied = (place?: object) => forClaude([{ folder: "C:\\N", note: { text: "Too dark", place } } as Listed]);
  expect(copied({ version: "0.4.12" })).toContain('"Too dark" (seen in version 0.4.12)\n');
  expect(copied()).toContain('"Too dark"\n');
});
