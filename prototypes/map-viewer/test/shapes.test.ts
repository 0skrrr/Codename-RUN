import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { cellToBoundary, gridDisk, gridRing, latLngToCell } from "h3-js";
import type { LngLat } from "../src/lab/geo.ts";
import { absorbIslands } from "../src/lab/islands.ts";
import { FULL_TILE, smoothRing, tileRing } from "../src/lab/shapes.ts";

const CENTER = latLngToCell(49.2265, 17.6667, 11);
const BOUNDARY = cellToBoundary(CENTER, true) as LngLat[];

function area(ring: readonly LngLat[]): number {
  return Math.abs(ring.slice(1).reduce((sum, [x, y], index) => sum + (ring[index]![0] * y - x * ring[index]![1]), 0)) / 2;
}

describe("tileRing", () => {
  it("keeps the plain hex when nothing is changed", () => {
    assert.deepEqual(tileRing(CENTER, FULL_TILE), BOUNDARY);
  });

  it("makes smaller and rounder tiles that stay closed", () => {
    const rounded = tileRing(CENTER, { scale: 0.9, rounding: 0.5 });

    assert.ok(area(rounded) < area(BOUNDARY) * 0.81);
    assert.ok(area(rounded) > area(BOUNDARY) * 0.7);
    assert.deepEqual(rounded[0], rounded.at(-1));
  });
});

describe("smoothRing", () => {
  it("leaves the border alone without passes", () => {
    assert.deepEqual(smoothRing(BOUNDARY, 0), BOUNDARY);
  });

  it("returns a closed ring with more, softer corners", () => {
    const smooth = smoothRing(BOUNDARY, 1);

    assert.ok(smooth.length > BOUNDARY.length);
    assert.deepEqual(smooth[0], smooth.at(-1));
  });
});

describe("absorbIslands", () => {
  const owners = new Map(gridDisk(CENTER, 5).map((cell) => [cell, 1]));
  for (const cell of gridDisk(CENTER, 1)) owners.set(cell, 2);
  owners.set(CENTER, 3);

  it("gives small islands to the player around them, also nested ones", () => {
    const merged = absorbIslands(owners, 20);

    assert.deepEqual(new Set(merged.values()), new Set([1]));
    assert.equal(merged.size, owners.size);
  });

  it("keeps islands that are big enough", () => {
    assert.equal(absorbIslands(owners, 6).get(gridRing(CENTER, 1)[0] as string), 2);
  });

  it("drops a small island that touches nobody", () => {
    assert.equal(absorbIslands(new Map([[CENTER, 1]]), 5).size, 0);
  });
});
