import { expect, it } from "vitest";
import { heightFor } from "./fit";

it("makes the small box as tall as its step, up to what its window has room for", () => {
  expect(heightFor(330.2, 520)).toBe(331);
  expect(heightFor(900, 520)).toBe(520);
  expect(heightFor(120, 520)).toBe(212);
});

it("gives a note the usual size", () => {
  expect(heightFor(null, 520)).toBe(212);
  // The window isn't there yet.
  expect(heightFor(null, 0)).toBe(212);
});
