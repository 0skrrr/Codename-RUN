import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { fastestStretch } from "../src/features/moderation/fastestStretch.ts";
import type { ReviewPoint } from "../src/features/moderation/types.ts";

const METERS_PER_DEGREE = 111_194.9;

function steadyRun(startSeconds: number, startMeters: number, metersPerSecond: number): ReviewPoint[] {
  return Array.from({ length: 13 }, (_, index) => ({
    atMs: (startSeconds + index * 5) * 1000,
    latitude: 49 + (startMeters + index * 5 * metersPerSecond) / METERS_PER_DEGREE,
    longitude: 17,
    startsSegment: false,
    isMock: false,
  }));
}

function metersPerSecond(points: readonly ReviewPoint[]): number {
  const { meters, durationMs } = fastestStretch(points);
  return Math.round((meters / durationMs) * 1000 * 10) / 10;
}

describe("fastest stretch of a run", () => {
  it("finds the fastest half minute", () => {
    assert.equal(metersPerSecond([...steadyRun(0, 0, 2), ...steadyRun(65, 125, 5)]), 5);
  });

  it("does not count the jump across a pause", () => {
    const [first, ...rest] = steadyRun(70, 5000, 2);
    assert.ok(first);

    assert.equal(metersPerSecond([...steadyRun(0, 0, 2), { ...first, startsSegment: true }, ...rest]), 2);
  });

  it("finds nothing in a run that is too short", () => {
    assert.equal(metersPerSecond(steadyRun(0, 0, 2).slice(0, 3)), 0);
  });
});
