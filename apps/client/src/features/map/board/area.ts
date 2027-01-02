import { cellToChildPos, cellToChildren, cellToParent, getResolution, polygonToCells } from "h3-js";
import type { Bounds, LngLat, PackedArea } from "../types.ts";
import { collect, hexFeature, type MapFeatures, type TileShape } from "./features.ts";

export const TERRAINS = ["open", "green", "forest", "built", "water"] as const;
export type Terrain = (typeof TERRAINS)[number];
export const TERRAIN_RESOLUTION = 11;

const ROAD_CLASSES = ["main", "street", "path"] as const;
const SUPPORTED_FORMAT = 1;
const BLOCK_RESOLUTION = 7;
const COORDINATE_SCALE = 1e5;
const MIN_WATER_CHILDREN = 2;

export interface GameArea {
  readonly roads: MapFeatures;
  terrainOf(cell: string): Terrain | undefined;
}

export function openArea(packed: PackedArea): GameArea {
  if (packed.formatVersion !== SUPPORTED_FORMAT) throw new Error("Unknown map area format");
  const known = new Map<string, Terrain | undefined>();
  const terrainOf = (cell: string): Terrain | undefined => {
    if (getResolution(cell) === TERRAIN_RESOLUTION) return storedTerrain(packed, cell);
    if (!known.has(cell)) {
      const children = cellToChildren(cell, getResolution(cell) + 1).map(terrainOf);
      known.set(cell, mainTerrain(children));
    }
    return known.get(cell);
  };
  return { roads: collect(packed.roads.map(roadFeature)), terrainOf };
}

export function terrainTiles(
  area: GameArea,
  [west, south, east, north]: Bounds,
  resolution: number,
  shape: TileShape,
): MapFeatures {
  const ring: LngLat[] = [
    [west, south],
    [east, south],
    [east, north],
    [west, north],
    [west, south],
  ];
  return collect(
    polygonToCells([ring], resolution, true).flatMap((cell) => {
      const terrain = area.terrainOf(cell);
      return terrain ? [hexFeature(cell, { terrain }, shape)] : [];
    }),
  );
}

function storedTerrain(packed: PackedArea, cell: string): Terrain | undefined {
  const block = packed.terrain[cellToParent(cell, BLOCK_RESOLUTION)];
  return block ? TERRAINS[Number(block[cellToChildPos(cell, BLOCK_RESOLUTION)])] : undefined;
}

function mainTerrain(children: readonly (Terrain | undefined)[]): Terrain | undefined {
  const counts = new Map<Terrain, number>();
  for (const terrain of children) {
    if (terrain) counts.set(terrain, (counts.get(terrain) ?? 0) + 1);
  }
  if ((counts.get("water") ?? 0) >= MIN_WATER_CHILDREN) return "water";
  return [...counts].sort(([, first], [, second]) => second - first)[0]?.[0];
}

function roadFeature([roadClass, name, ...deltas]: PackedArea["roads"][number]) {
  const coordinates: LngLat[] = [];
  let x = 0;
  let y = 0;
  for (let index = 0; index + 1 < deltas.length; index += 2) {
    x += deltas[index] ?? 0;
    y += deltas[index + 1] ?? 0;
    coordinates.push([x / COORDINATE_SCALE, y / COORDINATE_SCALE]);
  }
  return {
    type: "Feature",
    geometry: { type: "LineString", coordinates },
    properties: { roadClass: ROAD_CLASSES[roadClass] ?? "path", name },
  } as const;
}
