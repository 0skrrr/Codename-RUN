import assert from "node:assert/strict";
import { before, describe, it } from "node:test";
import type { ReviewPoint } from "../src/features/moderation/types.ts";

const METERS_PER_DEGREE = 111_194.9;

function pointAt(seconds: number, meters: number, startsSegment = false): ReviewPoint {
  return {
    atMs: seconds * 1000,
    latitude: 49 + meters / METERS_PER_DEGREE,
    longitude: 17,
    startsSegment,
    isMock: false,
  };
}

describe("top speed of a run", () => {
  let topSpeed: (points: readonly ReviewPoint[]) => string;

  before(async () => {
    Object.defineProperty(globalThis, "navigator", { value: { languages: ["en"] }, configurable: true });
    ({ topSpeed } = await import("../src/features/moderation/format.ts"));
  });

  it("finds the fastest half minute", () => {
    const slow = Array.from({ length: 13 }, (_, index) => pointAt(index * 5, index * 10));
    const fast = Array.from({ length: 12 }, (_, index) => pointAt(65 + index * 5, 120 + (index + 1) * 25));

    assert.equal(topSpeed([...slow, ...fast]), "18 km/h");
  });

  it("does not count the jump across a pause", () => {
    const first = Array.from({ length: 13 }, (_, index) => pointAt(index * 5, index * 10));
    const second = Array.from({ length: 13 }, (_, index) => pointAt(70 + index * 5, 5000 + index * 10, index === 0));

    assert.equal(topSpeed([...first, ...second]), "7.2 km/h");
  });
});
