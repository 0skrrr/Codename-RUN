import {
  cellsToMultiPolygon,
  cellToBoundary,
  cellToChildrenSize,
  cellToLatLng,
  cellToParent,
  getHexagonEdgeLengthAvg,
  getResolution,
  getHexagonAreaAvg,
  gridDisk,
  gridPathCells,
  latLngToCell,
  polygonToCells,
} from "h3-js";
import { featureCollection, type LabFeature, type LabFeatureCollection, type LngLat } from "./geo.ts";
import type { ColoredPlayer } from "./playerColors.ts";
import type { Run, TradeRoute } from "./scenario.ts";

export type Bounds = [west: number, south: number, east: number, north: number];

export interface OwnedCell {
  playerId: number;
  share: number;
}

const EARTH_CIRCUMFERENCE_METERS = 40_075_016.686;
const MAPLIBRE_TILE_PIXELS = 512;
const COARSEST_RESOLUTION = 0;
const MAX_FILL_CELLS = 150_000;
const CIRCLE_SEGMENTS = 64;
const METERS_PER_DEGREE_LATITUDE = 111_320;

const MIN_TRADE_HEX_SCALE = 0.3;
const PATH_CELL_WEIGHT = 3;
const GROWTH_CELL_WEIGHT = 1;
const KILOMETERS_PER_DEGREE_LATITUDE = 111.32;
const DEGREES_TO_RADIANS = Math.PI / 180;

export function pathCells(path: readonly LngLat[], resolution: number): string[] {
  const cells: string[] = [];
  for (const [longitude, latitude] of path) {
    const cell = latLngToCell(latitude, longitude, resolution);
    const last = cells[cells.length - 1];
    if (cell === last) continue;
    if (last === undefined) {
      cells.push(cell);
      continue;
    }
    cells.push(...connectingCells(last, cell));
  }
  return cells;
}

export function territoryOwnership(
  runs: readonly Run[],
  resolution: number,
  growth: number,
): Map<string, number> {
  const scores = new Map<string, Map<number, number>>();
  const addScore = (cell: string, playerId: number, weight: number): void => {
    const byPlayer = scores.get(cell) ?? new Map<number, number>();
    byPlayer.set(playerId, (byPlayer.get(playerId) ?? 0) + weight);
    scores.set(cell, byPlayer);
  };

  for (const run of runs) {
    const visited = new Set(pathCells(run.path, resolution));
    for (const cell of visited) addScore(cell, run.playerId, PATH_CELL_WEIGHT);
    if (growth === 0) continue;
    const grown = new Set([...visited].flatMap((cell) => gridDisk(cell, growth)));
    for (const cell of grown) if (!visited.has(cell)) addScore(cell, run.playerId, GROWTH_CELL_WEIGHT);
  }

  const owners = new Map<string, number>();
  for (const [cell, byPlayer] of scores) owners.set(cell, strongestPlayer(byPlayer));
  return owners;
}

export function fullyOwned(owners: ReadonlyMap<string, number>): Map<string, OwnedCell> {
  return new Map([...owners].map(([cell, playerId]) => [cell, { playerId, share: 1 }]));
}

export type AggregationRule = "mostOfClaimed" | "majorityOfArea" | "leaderOfMostlyClaimed";

const AREA_MAJORITY = 0.5;

export function aggregateOwnership(
  owners: ReadonlyMap<string, number>,
  resolution: number,
  minShare: number,
  rule: AggregationRule = "majorityOfArea",
): Map<string, OwnedCell> {
  let childResolution = resolution;
  for (const cell of owners.keys()) childResolution = Math.max(childResolution, getResolution(cell));
  const countsByParent = new Map<string, Map<number, number>>();
  for (const [cell, playerId] of owners) {
    const parent = getResolution(cell) > resolution ? cellToParent(cell, resolution) : cell;
    const weight = cellToChildrenSize(cell, childResolution);
    const counts = countsByParent.get(parent) ?? new Map<number, number>();
    counts.set(playerId, (counts.get(playerId) ?? 0) + weight);
    countsByParent.set(parent, counts);
  }

  const aggregated = new Map<string, OwnedCell>();
  for (const [parent, counts] of countsByParent) {
    const playerId = strongestPlayer(counts);
    const owned = counts.get(playerId) ?? 0;
    const total = [...counts.values()].reduce((sum, count) => sum + count, 0);
    if (rule !== "mostOfClaimed") {
      const area = cellToChildrenSize(parent, childResolution);
      const share = owned / area;
      const isDecisive = rule === "majorityOfArea" ? share >= AREA_MAJORITY : total / area > AREA_MAJORITY;
      if (isDecisive) aggregated.set(parent, { playerId, share });
      continue;
    }
    const share = owned / total;
    if (share >= minShare) aggregated.set(parent, { playerId, share });
  }
  return aggregated;
}

export function displayResolution(
  baseResolution: number,
  zoom: number,
  latitude: number,
  minHexPixels: number,
): number {
  const metersPerPixel =
    (EARTH_CIRCUMFERENCE_METERS * Math.cos(latitude * DEGREES_TO_RADIANS)) / (MAPLIBRE_TILE_PIXELS * 2 ** zoom);
  let resolution = baseResolution;
  while (resolution > COARSEST_RESOLUTION && getHexagonEdgeLengthAvg(resolution, "m") / metersPerPixel < minHexPixels) {
    resolution--;
  }
  return resolution;
}

export function territoryFeatures(owned: ReadonlyMap<string, OwnedCell>, players: readonly ColoredPlayer[]): LabFeatureCollection {
  const features: LabFeature[] = [];
  const cellsByPlayer = new Map<number, string[]>();
  for (const [cell, { playerId, share }] of owned) {
    const player = players[playerId];
    if (!player) continue;
    features.push(cellFeature(cell, { shape: "cell", ...playerProperties(player), share }));
    const playerCells = cellsByPlayer.get(playerId);
    if (playerCells) playerCells.push(cell);
    else cellsByPlayer.set(playerId, [cell]);
  }
  for (const [playerId, cells] of cellsByPlayer) {
    const player = players[playerId] as ColoredPlayer;
    features.push({
      type: "Feature",
      geometry: { type: "MultiPolygon", coordinates: cellsToMultiPolygon(cells, true) as LngLat[][][] },
      properties: { shape: "merged", ...playerProperties(player) },
    });
  }
  return featureCollection(features);
}

function playerProperties({ color, borderColor, borderScale, heightFactor }: ColoredPlayer): LabFeature["properties"] {
  return { color, borderColor, borderScale, heightFactor };
}

export function runFeatures(
  runs: readonly Run[],
  players: readonly ColoredPlayer[],
  resolution: number,
): { lines: LabFeatureCollection; cells: LabFeatureCollection } {
  const lines: LabFeature[] = [];
  const cells: LabFeature[] = [];
  for (const run of runs) {
    const color = players[run.playerId]?.color ?? "#000000";
    lines.push({ type: "Feature", geometry: { type: "LineString", coordinates: run.path }, properties: { color } });
    for (const cell of new Set(pathCells(run.path, resolution))) cells.push(cellFeature(cell, { color }));
  }
  return { lines: featureCollection(lines), cells: featureCollection(cells) };
}

export function tradeRouteFeatures(
  routes: readonly TradeRoute[],
  resolution: number,
  isSizedByBandwidth = false,
): { lines: LabFeatureCollection; cells: LabFeatureCollection } {
  const lines: LabFeature[] = [];
  const widestByCell = new Map<string, { routeId: number; bandwidth: number; share: number }>();
  for (const route of routes) {
    for (const segment of route.segments) {
      const properties = { routeId: route.id, bandwidth: segment.bandwidth, share: segment.bandwidthShare };
      lines.push({ type: "Feature", geometry: { type: "LineString", coordinates: segment.path }, properties });
      for (const cell of pathCells(segment.path, resolution)) {
        if (segment.bandwidth > (widestByCell.get(cell)?.bandwidth ?? 0)) widestByCell.set(cell, properties);
      }
    }
  }
  const cells = [...widestByCell].map(([cell, properties]) => {
    const scale = isSizedByBandwidth ? MIN_TRADE_HEX_SCALE + (1 - MIN_TRADE_HEX_SCALE) * properties.share : 1;
    return cellFeature(cell, properties, scale);
  });
  return { lines: featureCollection(lines), cells: featureCollection(cells) };
}

export function gridFeatures(bounds: Bounds, resolution: number, maxCells: number): LabFeatureCollection | undefined {
  if (estimatedCellCount(bounds, resolution) > maxCells) return undefined;
  const [west, south, east, north] = bounds;
  const ring: LngLat[] = [
    [west, south],
    [east, south],
    [east, north],
    [west, north],
    [west, south],
  ];
  const cells = polygonToCells([ring], resolution, true);
  return featureCollection(
    cells.map((cell) => ({
      type: "Feature",
      geometry: { type: "LineString", coordinates: cellToBoundary(cell, true) as LngLat[] },
      properties: {},
    })),
  );
}

export function estimatedCellCount([west, south, east, north]: Bounds, resolution: number): number {
  const middleLatitude = ((south + north) / 2) * DEGREES_TO_RADIANS;
  const widthKm = (east - west) * KILOMETERS_PER_DEGREE_LATITUDE * Math.cos(middleLatitude);
  const heightKm = (north - south) * KILOMETERS_PER_DEGREE_LATITUDE;
  return (widthKm * heightKm) / getHexagonAreaAvg(resolution, "km2");
}

export function boardResolution(bounds: Bounds, preferred: number, maxCells: number): number {
  let resolution = preferred;
  while (resolution > COARSEST_RESOLUTION && estimatedCellCount(bounds, resolution) > maxCells) resolution--;
  return resolution;
}

function connectingCells(from: string, to: string): string[] {
  try {
    return gridPathCells(from, to).slice(1);
  } catch {
    return [to];
  }
}

function strongestPlayer(scores: ReadonlyMap<number, number>): number {
  let best = -1;
  let bestScore = -Infinity;
  for (const [playerId, score] of scores) {
    if (score > bestScore || (score === bestScore && playerId < best)) {
      best = playerId;
      bestScore = score;
    }
  }
  return best;
}

export function cellFeature(cell: string, properties: Record<string, string | number>, scale = 1): LabFeature {
  const [latitude, longitude] = cellToLatLng(cell);
  const boundary = cellToBoundary(cell, true) as LngLat[];
  const ring = boundary.map(([x, y]): LngLat => [longitude + (x - longitude) * scale, latitude + (y - latitude) * scale]);
  return { type: "Feature", geometry: { type: "Polygon", coordinates: [scale === 1 ? boundary : ring] }, properties };
}

export function playAreaCells(center: LngLat, radiusMeters: number, resolution: number): string[] {
  const [longitude, latitude] = center;
  const metersPerDegreeLongitude = METERS_PER_DEGREE_LATITUDE * Math.cos(latitude * DEGREES_TO_RADIANS);
  const ring: LngLat[] = [];
  for (let step = 0; step <= CIRCLE_SEGMENTS; step++) {
    const angle = (2 * Math.PI * step) / CIRCLE_SEGMENTS;
    ring.push([
      longitude + (radiusMeters * Math.cos(angle)) / metersPerDegreeLongitude,
      latitude + (radiusMeters * Math.sin(angle)) / METERS_PER_DEGREE_LATITUDE,
    ]);
  }
  return polygonToCells([ring], resolution, true);
}

export function fillTerritory(
  owners: ReadonlyMap<string, number>,
  center: LngLat,
  radiusMeters: number,
  fillFraction: number,
  baseResolution: number,
): Map<string, number> {
  if (fillFraction <= 0 || owners.size === 0) return new Map(owners);
  const resolution = fillResolution(radiusMeters, baseResolution);
  const area = new Set(playAreaCells(center, radiusMeters, resolution));
  const target = Math.min(area.size, Math.ceil(area.size * fillFraction));

  const claimed = new Map<string, number>();
  for (const [cell, playerId] of owners) {
    const coarse = cellToParent(cell, resolution);
    if (area.has(coarse) && !claimed.has(coarse)) claimed.set(coarse, playerId);
  }
  const seeds = new Set(claimed.keys());

  let frontier = [...claimed.entries()];
  while (claimed.size < target && frontier.length > 0) {
    const next: [string, number][] = [];
    for (const [cell, playerId] of frontier) {
      for (const neighbour of gridDisk(cell, 1)) {
        if (claimed.size >= target) break;
        if (!area.has(neighbour) || claimed.has(neighbour)) continue;
        claimed.set(neighbour, playerId);
        next.push([neighbour, playerId]);
      }
    }
    frontier = next;
  }

  const filled = new Map(owners);
  for (const [cell, playerId] of claimed) if (!seeds.has(cell)) filled.set(cell, playerId);
  return filled;
}

function fillResolution(radiusMeters: number, baseResolution: number): number {
  const areaKm2 = Math.PI * (radiusMeters / 1000) ** 2;
  let resolution = baseResolution;
  while (resolution > COARSEST_RESOLUTION && areaKm2 / getHexagonAreaAvg(resolution, "km2") > MAX_FILL_CELLS) {
    resolution--;
  }
  return resolution;
}
