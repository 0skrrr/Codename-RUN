import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { latLngToCell } from "h3-js";
import type { LngLat } from "../src/lab/geo.ts";
import { createTerrainIndex, terrainFeatures } from "../src/lab/terrain.ts";

const RESOLUTION = 11;

function square([west, south]: LngLat, size: number): LngLat[] {
  return [
    [west, south],
    [west + size, south],
    [west + size, south + size],
    [west, south + size],
    [west, south],
  ];
}

function polygon(kind: string, ...rings: LngLat[][]) {
  return { geometry: { type: "Polygon", coordinates: rings }, properties: { kind } };
}

const index = createTerrainIndex({
  landcover: {
    features: [
      polygon("forest", square([17.6, 49.2], 0.02), square([17.608, 49.208], 0.004)),
      polygon("meadow", square([17.63, 49.2], 0.01)),
      polygon("residential", square([17.65, 49.2], 0.01)),
    ],
  },
  water: { features: [polygon("water", square([17.6, 49.2], 0.005))] },
  waterways: {
    features: [
      { geometry: { type: "LineString", coordinates: [[17.63, 49.205], [17.64, 49.205]] }, properties: { kind: "river" } },
      { geometry: { type: "LineString", coordinates: [[17.63, 49.202], [17.64, 49.202]] }, properties: { kind: "stream" } },
    ],
  },
  buildings: { features: [polygon("house", square([17.655, 49.205], 0.0001))] },
});

function terrainAt(longitude: number, latitude: number): string {
  return index.terrainOf(latLngToCell(latitude, longitude, RESOLUTION), RESOLUTION);
}

describe("createTerrainIndex", () => {
  it("recognises woods, fields and buildings", () => {
    assert.equal(terrainAt(17.617, 49.217), "forest");
    assert.equal(terrainAt(17.635, 49.208), "green");
    assert.equal(terrainAt(17.655, 49.205), "built");
  });

  it("puts water above everything else", () => {
    assert.equal(terrainAt(17.602, 49.202), "water");
    assert.equal(terrainAt(17.635, 49.205), "water");
  });

  it("ignores streams, holes in a wood and land without buildings", () => {
    assert.equal(terrainAt(17.635, 49.202), "green");
    assert.equal(terrainAt(17.61, 49.21), "open");
    assert.equal(terrainAt(17.652, 49.202), "open");
  });
});

describe("terrainFeatures", () => {
  it("covers the view with one tile per hex", () => {
    const { features } = terrainFeatures(index, [17.6, 49.2, 17.61, 49.21], RESOLUTION);

    assert.ok(features.length > 200);
    assert.ok(features.every((feature) => typeof feature.properties["terrain"] === "string"));
  });
});
