import { cellToChildren, cellToLatLng, gridPathCells, latLngToCell } from "h3-js";
import type { Feature, FeatureCollection, Position } from "../geojson.ts";

export const TERRAINS = ["open", "green", "forest", "built", "water"] as const;
export type Terrain = (typeof TERRAINS)[number];

export interface TerrainInput {
  readonly landcover: FeatureCollection;
  readonly water: FeatureCollection;
  readonly waterways: FeatureCollection;
  readonly buildings: FeatureCollection;
}

export type TerrainLookup = (cell: string) => Terrain;

interface IndexedPolygon {
  readonly rings: Position[][];
  readonly terrain: Terrain;
  west: number;
  south: number;
  east: number;
  north: number;
}

type Buckets = ReadonlyMap<string, readonly IndexedPolygon[]>;

const BUCKET_DEGREES = 0.01;
const FOREST_KINDS: ReadonlySet<string> = new Set(["forest", "wood", "scrub"]);
const GREEN_KINDS: ReadonlySet<string> = new Set([
  "meadow",
  "grass",
  "grassland",
  "village_green",
  "recreation_ground",
  "heath",
  "farmland",
  "orchard",
  "vineyard",
  "allotments",
  "cemetery",
  "park",
  "garden",
  "pitch",
  "playground",
  "golf_course",
]);
const WIDE_WATERWAY_KINDS: ReadonlySet<string> = new Set(["river", "canal"]);

export function createTerrainLookup(input: TerrainInput, resolution: number): TerrainLookup {
  const waterAreas = bucketPolygons(input.water, () => "water");
  const landAreas = bucketPolygons(input.landcover, landcoverTerrain);
  const riverCells = new Set(
    input.waterways.features.flatMap((feature) => wideWaterwayCells(feature, resolution)),
  );
  const builtCells = new Set(
    input.buildings.features.flatMap((feature) => buildingCell(feature, resolution)),
  );
  return (cell) => {
    const [latitude, longitude] = cellToLatLng(cell);
    const center: Position = [longitude, latitude];
    if (riverCells.has(cell) || terrainAt(waterAreas, center)) return "water";
    if (builtCells.has(cell)) return "built";
    return terrainAt(landAreas, center) ?? "open";
  };
}

export function packTerrain(parent: string, resolution: number, terrainOf: TerrainLookup): string {
  return cellToChildren(parent, resolution)
    .map((cell) => TERRAINS.indexOf(terrainOf(cell)))
    .join("");
}

function wideWaterwayCells({ geometry, properties }: Feature, resolution: number): string[] {
  if (geometry.type !== "LineString" || !WIDE_WATERWAY_KINDS.has(properties.kind ?? "")) return [];
  const cells = geometry.coordinates.map(([longitude, latitude]) =>
    latLngToCell(latitude, longitude, resolution),
  );
  return cells.flatMap((cell, index) => gridPathCells(cells[index - 1] ?? cell, cell));
}

function buildingCell(building: Feature, resolution: number): string[] {
  const corner = polygonsOf(building)[0]?.[0]?.[0];
  return corner ? [latLngToCell(corner[1], corner[0], resolution)] : [];
}

function landcoverTerrain(kind: string): Terrain | undefined {
  if (FOREST_KINDS.has(kind)) return "forest";
  return GREEN_KINDS.has(kind) ? "green" : undefined;
}

function bucketPolygons(
  collection: FeatureCollection,
  terrainOfKind: (kind: string) => Terrain | undefined,
): Buckets {
  const buckets = new Map<string, IndexedPolygon[]>();
  for (const feature of collection.features) {
    const terrain = terrainOfKind(feature.properties.kind ?? "");
    if (!terrain) continue;
    for (const rings of polygonsOf(feature)) addToBuckets(buckets, indexPolygon(rings, terrain));
  }
  return buckets;
}

function polygonsOf({ geometry }: Feature): Position[][][] {
  if (geometry.type === "Polygon") return [geometry.coordinates];
  return geometry.type === "MultiPolygon" ? geometry.coordinates : [];
}

function indexPolygon(rings: Position[][], terrain: Terrain): IndexedPolygon {
  const polygon: IndexedPolygon = {
    rings,
    terrain,
    west: Infinity,
    south: Infinity,
    east: -Infinity,
    north: -Infinity,
  };
  for (const [longitude, latitude] of rings[0] ?? []) {
    polygon.west = Math.min(polygon.west, longitude);
    polygon.east = Math.max(polygon.east, longitude);
    polygon.south = Math.min(polygon.south, latitude);
    polygon.north = Math.max(polygon.north, latitude);
  }
  return polygon;
}

function addToBuckets(buckets: Map<string, IndexedPolygon[]>, polygon: IndexedPolygon): void {
  for (let x = bucketOf(polygon.west); x <= bucketOf(polygon.east); x++) {
    for (let y = bucketOf(polygon.south); y <= bucketOf(polygon.north); y++) {
      const key = `${x},${y}`;
      const bucket = buckets.get(key);
      if (bucket) bucket.push(polygon);
      else buckets.set(key, [polygon]);
    }
  }
}

function bucketOf(degrees: number): number {
  return Math.floor(degrees / BUCKET_DEGREES);
}

function terrainAt(buckets: Buckets, point: Position): Terrain | undefined {
  const candidates = buckets.get(`${bucketOf(point[0])},${bucketOf(point[1])}`) ?? [];
  const found = candidates.filter((polygon) => contains(polygon, point));
  return found.some(({ terrain }) => terrain === "forest") ? "forest" : found[0]?.terrain;
}

function contains(polygon: IndexedPolygon, point: Position): boolean {
  const [longitude, latitude] = point;
  const isInBox =
    longitude >= polygon.west &&
    longitude <= polygon.east &&
    latitude >= polygon.south &&
    latitude <= polygon.north;
  return isInBox && polygon.rings.filter((ring) => isInsideRing(ring, point)).length % 2 === 1;
}

function isInsideRing(ring: readonly Position[], [longitude, latitude]: Position): boolean {
  let isInside = false;
  for (let index = 1; index < ring.length; index++) {
    const [x1, y1] = ring[index - 1] as Position;
    const [x2, y2] = ring[index] as Position;
    if (y1 > latitude === y2 > latitude) continue;
    if (longitude < ((x2 - x1) * (latitude - y1)) / (y2 - y1) + x1) isInside = !isInside;
  }
  return isInside;
}
