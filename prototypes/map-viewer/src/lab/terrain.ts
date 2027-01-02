import { cellToLatLng, latLngToCell, polygonToCells } from "h3-js";
import { featureCollection, type LabFeatureCollection, type LngLat } from "./geo.ts";
import { cellFeature, pathCells, type Bounds } from "./hexes.ts";
import { FULL_TILE, type TileShape } from "./shapes.ts";

export const TERRAINS = ["water", "forest", "green", "built", "open"] as const;
export type Terrain = (typeof TERRAINS)[number];

interface GeoFeature {
  geometry?: { type?: string; coordinates?: unknown };
  properties?: { kind?: string } | null;
}

export interface GeoCollection {
  features?: readonly GeoFeature[];
}

export interface TerrainInput {
  landcover: GeoCollection;
  water: GeoCollection;
  waterways: GeoCollection;
  buildings: GeoCollection;
}

export interface TerrainIndex {
  terrainOf(cell: string, resolution: number): Terrain;
}

interface IndexedPolygon {
  rings: LngLat[][];
  terrain: Terrain;
  west: number;
  south: number;
  east: number;
  north: number;
}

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

export function createTerrainIndex(input: TerrainInput): TerrainIndex {
  const waterBuckets = bucketPolygons(input.water, () => "water");
  const landBuckets = bucketPolygons(input.landcover, landcoverTerrain);
  const rivers = (input.waterways.features ?? [])
    .filter(({ geometry, properties }) => geometry?.type === "LineString" && WIDE_WATERWAY_KINDS.has(properties?.kind ?? ""))
    .map(({ geometry }) => geometry?.coordinates as LngLat[]);
  const buildingPoints = (input.buildings.features ?? [])
    .map((feature) => polygonsOf(feature)[0]?.[0]?.[0])
    .filter((point) => point !== undefined);
  const cellsByResolution = new Map<number, { river: Set<string>; built: Set<string>; known: Map<string, Terrain> }>();

  const layersAt = (resolution: number) => {
    const existing = cellsByResolution.get(resolution);
    if (existing) return existing;
    const created = {
      river: new Set(rivers.flatMap((path) => pathCells(path, resolution))),
      built: new Set(buildingPoints.map(([longitude, latitude]) => latLngToCell(latitude, longitude, resolution))),
      known: new Map<string, Terrain>(),
    };
    cellsByResolution.set(resolution, created);
    return created;
  };

  const classify = (cell: string, resolution: number): Terrain => {
    const { river, built } = layersAt(resolution);
    const [latitude, longitude] = cellToLatLng(cell);
    const point: LngLat = [longitude, latitude];
    if (river.has(cell) || terrainAt(waterBuckets, point)) return "water";
    if (built.has(cell)) return "built";
    return terrainAt(landBuckets, point) ?? "open";
  };

  return {
    terrainOf(cell, resolution) {
      const { known } = layersAt(resolution);
      const cached = known.get(cell);
      if (cached) return cached;
      const terrain = classify(cell, resolution);
      known.set(cell, terrain);
      return terrain;
    },
  };
}

export function terrainFeatures(index: TerrainIndex, bounds: Bounds, resolution: number, shape: TileShape = FULL_TILE): LabFeatureCollection {
  const [west, south, east, north] = bounds;
  const ring: LngLat[] = [
    [west, south],
    [east, south],
    [east, north],
    [west, north],
    [west, south],
  ];
  const cells = polygonToCells([ring], resolution, true);
  return featureCollection(cells.map((cell) => cellFeature(cell, { terrain: index.terrainOf(cell, resolution) }, shape)));
}

function landcoverTerrain(kind: string): Terrain | undefined {
  if (FOREST_KINDS.has(kind)) return "forest";
  return GREEN_KINDS.has(kind) ? "green" : undefined;
}

function bucketPolygons(
  collection: GeoCollection,
  terrainForKind: (kind: string) => Terrain | undefined,
): Map<string, IndexedPolygon[]> {
  const buckets = new Map<string, IndexedPolygon[]>();
  for (const feature of collection.features ?? []) {
    const terrain = terrainForKind(feature.properties?.kind ?? "");
    if (!terrain) continue;
    for (const rings of polygonsOf(feature)) addToBuckets(buckets, indexPolygon(rings, terrain));
  }
  return buckets;
}

function polygonsOf({ geometry }: GeoFeature): LngLat[][][] {
  if (geometry?.type === "Polygon") return [geometry.coordinates as LngLat[][]];
  return geometry?.type === "MultiPolygon" ? (geometry.coordinates as LngLat[][][]) : [];
}

function indexPolygon(rings: LngLat[][], terrain: Terrain): IndexedPolygon {
  const polygon = { rings, terrain, west: Infinity, south: Infinity, east: -Infinity, north: -Infinity };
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

function terrainAt(buckets: ReadonlyMap<string, IndexedPolygon[]>, point: LngLat): Terrain | undefined {
  const candidates = buckets.get(`${bucketOf(point[0])},${bucketOf(point[1])}`) ?? [];
  const found = candidates.filter((polygon) => contains(polygon, point)).map((polygon) => polygon.terrain);
  return found.includes("forest") ? "forest" : found[0];
}

function bucketOf(degrees: number): number {
  return Math.floor(degrees / BUCKET_DEGREES);
}

function contains(polygon: IndexedPolygon, point: LngLat): boolean {
  const [longitude, latitude] = point;
  if (longitude < polygon.west || longitude > polygon.east || latitude < polygon.south || latitude > polygon.north) return false;
  return polygon.rings.filter((ring) => isInsideRing(ring, point)).length % 2 === 1;
}

function isInsideRing(ring: readonly LngLat[], [longitude, latitude]: LngLat): boolean {
  let isInside = false;
  for (let index = 1; index < ring.length; index++) {
    const [x1, y1] = ring[index - 1] as LngLat;
    const [x2, y2] = ring[index] as LngLat;
    if (y1 > latitude === y2 > latitude) continue;
    if (longitude < ((x2 - x1) * (latitude - y1)) / (y2 - y1) + x1) isInside = !isInside;
  }
  return isInside;
}
