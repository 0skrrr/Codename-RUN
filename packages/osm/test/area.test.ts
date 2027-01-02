import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { cellToChildPos, cellToParent, latLngToCell } from "h3-js";
import {
  COORDINATE_SCALE,
  packArea,
  ROAD_CLASSES,
  TERRAIN_PARENT_RESOLUTION,
  TERRAIN_RESOLUTION,
  TERRAINS,
  type Feature,
  type FeatureCollection,
  type Geometry,
  type PackedArea,
  type Position,
} from "../src/index.ts";

const FOREST_CENTER: Position = [17.66, 49.22];
const HOUSE: Position = [17.67, 49.22];
const OPEN_FIELD: Position = [17.68, 49.22];

function collection(...features: [string, Geometry, string?][]): FeatureCollection {
  return {
    type: "FeatureCollection",
    features: features.map(([kind, geometry, name], index): Feature => ({
      type: "Feature",
      id: `w${index}`,
      geometry,
      properties: name ? { kind, name } : { kind },
    })),
  };
}

function squareAround([x, y]: Position, halfSize: number): Geometry {
  return {
    type: "Polygon",
    coordinates: [
      [
        [x - halfSize, y - halfSize],
        [x + halfSize, y - halfSize],
        [x + halfSize, y + halfSize],
        [x - halfSize, y + halfSize],
        [x - halfSize, y - halfSize],
      ],
    ],
  };
}

const area = packArea({
  landcover: collection(["wood", squareAround(FOREST_CENTER, 0.002)]),
  water: collection(),
  waterways: collection(),
  buildings: collection(["house", { type: "Polygon", coordinates: [[HOUSE, [17.6701, 49.22], HOUSE]] }]),
  roads: collection(
    ["primary", { type: "LineString", coordinates: [FOREST_CENTER, HOUSE, OPEN_FIELD] }, "Dlouhá"],
    ["footway", { type: "LineString", coordinates: [HOUSE, [17.67, 49.221]] }],
  ),
});

function terrainOf(packed: PackedArea, [longitude, latitude]: Position): string | undefined {
  const cell = latLngToCell(latitude, longitude, TERRAIN_RESOLUTION);
  const block = packed.terrain[cellToParent(cell, TERRAIN_PARENT_RESOLUTION)];
  return TERRAINS[Number(block?.[cellToChildPos(cell, TERRAIN_PARENT_RESOLUTION)])];
}

describe("packed area", () => {
  it("finds the terrain of a hex by its position inside its block", () => {
    assert.equal(terrainOf(area, FOREST_CENTER), "forest");
    assert.equal(terrainOf(area, HOUSE), "built");
    assert.equal(terrainOf(area, OPEN_FIELD), "open");
  });

  it("keeps road names, classes and ends, and drops points that add nothing", () => {
    const [main, path] = area.roads;
    assert.ok(main && path);

    const [roadClass, name, startX, startY, deltaX, deltaY, ...rest] = main;
    assert.equal(ROAD_CLASSES[roadClass], "main");
    assert.equal(name, "Dlouhá");
    assert.deepEqual(rest, []);
    assert.equal(startX, Math.round(FOREST_CENTER[0] * COORDINATE_SCALE));
    assert.equal(startY, Math.round(FOREST_CENTER[1] * COORDINATE_SCALE));
    assert.deepEqual([deltaX, deltaY], [2000, 0]);
    assert.equal(ROAD_CLASSES[path[0]], "path");
  });
});
