import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { cellToLatLng, gridDisk, gridRing, latLngToCell } from "h3-js";
import { captureTerritory, enclosedHexes, pass } from "../src/app/capture.ts";
import type { LngLat } from "../src/lab/geo.ts";

const RESOLUTION = 11;
const CENTER = latLngToCell(49.2265, 17.6667, RESOLUTION);
const RING = gridRing(CENTER, 4);
const RULES = { maxStrength: 3, maxLoopHexes: 1_000, resolution: RESOLUTION };
const loop = [...RING, RING[0] as string].map((hex): LngLat => {
  const [latitude, longitude] = cellToLatLng(hex);
  return [longitude, latitude];
});

describe("pass", () => {
  it("claims, strengthens up to the limit, and wears a rival down before taking over", () => {
    let hex = pass(undefined, 1, 3);
    for (let run = 0; run < 5; run++) hex = pass(hex, 1, 3);
    assert.deepEqual(hex, { ownerNumber: 1, strengthPercent: 300 });

    hex = pass(pass(hex, 2, 3), 2, 3);
    assert.deepEqual(hex, { ownerNumber: 1, strengthPercent: 100 });
    assert.deepEqual(pass(hex, 2, 3), { ownerNumber: 2, strengthPercent: 100 });
  });
});

describe("enclosedHexes", () => {
  it("finds the inside of a closed loop", () => {
    assert.deepEqual(new Set(enclosedHexes(new Set(RING), RESOLUTION)), new Set(gridDisk(CENTER, 3)));
  });

  it("finds nothing when the loop is open", () => {
    assert.equal(enclosedHexes(new Set(RING.slice(2)), RESOLUTION).length, 0);
  });
});

describe("captureTerritory", () => {
  it("claims the loop and its inside, up to the limit", () => {
    const run = { ownerNumber: 1, path: loop };

    assert.equal(captureTerritory([run], RULES).size, gridDisk(CENTER, 4).length);
    assert.equal(captureTerritory([run], { ...RULES, maxLoopHexes: 5 }).size, RING.length + 5);
  });

  it("leaves hexes inside a loop alone when someone already holds them", () => {
    const [latitude, longitude] = cellToLatLng(CENTER);
    const rivalRun = { ownerNumber: 2, path: [[longitude, latitude]] as LngLat[] };

    const owned = captureTerritory([rivalRun, { ownerNumber: 1, path: loop }], RULES);

    assert.deepEqual(owned.get(CENTER), { ownerNumber: 2, strengthPercent: 100 });
  });
});
