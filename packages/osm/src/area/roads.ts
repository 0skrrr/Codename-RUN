import type { Feature, FeatureCollection, Position } from "../geojson.ts";

export const ROAD_CLASSES = ["main", "street", "path"] as const;
export type RoadClass = (typeof ROAD_CLASSES)[number];
export type PackedRoad = readonly [roadClass: number, name: string, ...deltas: number[]];

export const COORDINATE_SCALE = 1e5;

const MAIN_KINDS: ReadonlySet<string> = new Set([
  "motorway",
  "motorway_link",
  "trunk",
  "trunk_link",
  "primary",
  "primary_link",
  "secondary",
  "secondary_link",
  "tertiary",
  "tertiary_link",
]);
const PATH_KINDS: ReadonlySet<string> = new Set([
  "path",
  "footway",
  "cycleway",
  "bridleway",
  "steps",
  "track",
]);
const TOLERANCE_DEGREES = 0.00002;

export function packRoads(roads: FeatureCollection): PackedRoad[] {
  return roads.features.flatMap(packRoad);
}

function packRoad({ geometry, properties }: Feature): PackedRoad[] {
  if (geometry.type !== "LineString") return [];
  const points = simplify(geometry.coordinates).map(toWholeNumbers);
  const deltas = points.flatMap(([x, y], index) => {
    const [previousX, previousY] = points[index - 1] ?? [0, 0];
    return [x - previousX, y - previousY];
  });
  return [[ROAD_CLASSES.indexOf(roadClass(properties.kind ?? "")), properties.name ?? "", ...deltas]];
}

function roadClass(kind: string): RoadClass {
  if (MAIN_KINDS.has(kind)) return "main";
  return PATH_KINDS.has(kind) ? "path" : "street";
}

function toWholeNumbers([longitude, latitude]: Position): Position {
  return [Math.round(longitude * COORDINATE_SCALE), Math.round(latitude * COORDINATE_SCALE)];
}

function simplify(points: readonly Position[]): Position[] {
  const first = points[0];
  const last = points[points.length - 1];
  if (!first || !last || points.length <= 2) return [...points];
  let farthest = 0;
  let farthestDistance = 0;
  points.forEach((point, index) => {
    const distance = distanceToSegment(point, first, last);
    if (distance > farthestDistance) [farthest, farthestDistance] = [index, distance];
  });
  if (farthestDistance <= TOLERANCE_DEGREES) return [first, last];
  return [
    ...simplify(points.slice(0, farthest + 1)).slice(0, -1),
    ...simplify(points.slice(farthest)),
  ];
}

function distanceToSegment([x, y]: Position, [x1, y1]: Position, [x2, y2]: Position): number {
  const lengthSquared = (x2 - x1) ** 2 + (y2 - y1) ** 2;
  const along = lengthSquared === 0 ? 0 : ((x - x1) * (x2 - x1) + (y - y1) * (y2 - y1)) / lengthSquared;
  const share = Math.min(1, Math.max(0, along));
  return Math.hypot(x - (x1 + share * (x2 - x1)), y - (y1 + share * (y2 - y1)));
}
