import { latLngToCell } from "h3-js";
import type { FeatureCollection, Position } from "../geojson.ts";
import { packRoads, type PackedRoad } from "./roads.ts";
import { createTerrainLookup, packTerrain, type TerrainInput } from "./terrain.ts";

export const AREA_FORMAT_VERSION = 1;
export const TERRAIN_RESOLUTION = 11;
export const TERRAIN_PARENT_RESOLUTION = 7;

export interface AreaLayers extends TerrainInput {
  readonly roads: FeatureCollection;
}

export interface PackedArea {
  readonly formatVersion: number;
  readonly terrain: Readonly<Record<string, string>>;
  readonly roads: readonly PackedRoad[];
}

export function packArea(layers: AreaLayers): PackedArea {
  const terrainOf = createTerrainLookup(layers, TERRAIN_RESOLUTION);
  const parents = new Set(layers.roads.features.flatMap(({ geometry }) => parentCells(geometry)));
  return {
    formatVersion: AREA_FORMAT_VERSION,
    terrain: Object.fromEntries(
      [...parents].sort().map((parent) => [parent, packTerrain(parent, TERRAIN_RESOLUTION, terrainOf)]),
    ),
    roads: packRoads(layers.roads),
  };
}

function parentCells(geometry: FeatureCollection["features"][number]["geometry"]): string[] {
  if (geometry.type !== "LineString") return [];
  return geometry.coordinates.map(([longitude, latitude]: Position) =>
    latLngToCell(latitude, longitude, TERRAIN_PARENT_RESOLUTION),
  );
}
