import { distanceMeters, type LngLat } from "./geo.ts";
import { pickIndex, seededRandom, type Random } from "./random.ts";
import { pickStartVertex, randomWalk, shortestPath, type RoadGraph } from "./roadGraph.ts";

export interface Player {
  id: number;
  color: string;
  heightFactor: number;
}

export interface Run {
  playerId: number;
  path: LngLat[];
}

export const RESOURCES = ["wood", "stone", "iron", "gold", "food"] as const;
export type Resource = (typeof RESOURCES)[number];

export const YOUR_PLAYER_ID = 0;

export interface Shipment {
  ownerId: number;
  resource: Resource;
  amount: number;
}

export interface TradeSegment {
  path: LngLat[];
  bandwidth: number;
  bandwidthShare: number;
}

export interface TradeRoute {
  id: number;
  path: LngLat[];
  segments: TradeSegment[];
  bandwidth: number;
  bandwidthShare: number;
  shipments: Shipment[];
}

export interface Scenario {
  players: Player[];
  runs: Run[];
  tradeRoutes: TradeRoute[];
}

export interface ScenarioOptions {
  seed: number;
  players: number;
  runsPerPlayer: number;
  runLengthMeters: number;
  tradeRoutes: number;
  bandwidthVariation: number;
}

export const PLAYER_COLORS = [
  "#f4a3a8",
  "#9cc3ef",
  "#9fdcc8",
  "#f8c99b",
  "#c6b3f5",
  "#f6e19a",
  "#a8e6a1",
  "#f5b0d3",
] as const;

const GOLDEN_ANGLE_DEGREES = 137.508;
const GENERATED_SATURATION = 70;
const GENERATED_LIGHTNESS = 78;

export function playerColor(index: number): string {
  const fixed = PLAYER_COLORS[index];
  if (fixed) return fixed;
  return `hsl(${((index * GOLDEN_ANGLE_DEGREES) % 360).toFixed(1)}, ${GENERATED_SATURATION}%, ${GENERATED_LIGHTNESS}%)`;
}

const MIN_BANDWIDTH_EXPONENT = 5;
const BANDWIDTH_EXPONENT_RANGE = 1.3;
const BANDWIDTH_ROUNDING = 1_000;
const MIN_SHIPMENT = 10_000;
const SHIPMENT_RANGE = 80_000;
const SHIPMENT_ROUNDING = 1_000;
const MIN_USAGE = 0.2;
const USAGE_RANGE = 0.75;
const MIN_HEIGHT_FACTOR = 0.4;
const HEIGHT_FACTOR_RANGE = 1.2;
const TRADE_ROUTE_LENGTH_FACTOR = 1.5;
const TRADE_SEGMENT_METERS = 400;

export function generateScenario(graph: RoadGraph, options: ScenarioOptions): Scenario {
  const random = seededRandom(options.seed);
  const segmentRandom = seededRandom(options.seed);
  const players: Player[] = [];
  const runs: Run[] = [];
  const homes: number[] = [];

  for (let id = 0; id < options.players; id++) {
    players.push({
      id,
      color: playerColor(id),
      heightFactor: MIN_HEIGHT_FACTOR + random() * HEIGHT_FACTOR_RANGE,
    });
    const home = pickStartVertex(graph, random);
    if (home === undefined) continue;
    homes.push(home);
    for (let run = 0; run < options.runsPerPlayer; run++) {
      runs.push({ playerId: id, path: randomWalk(graph, home, options.runLengthMeters, random) });
    }
  }

  const tradeRoutes: TradeRoute[] = [];
  for (let id = 0; id < options.tradeRoutes; id++) {
    const start = pickStartVertex(graph, random);
    if (start === undefined) break;
    const exponent = MIN_BANDWIDTH_EXPONENT + random() * BANDWIDTH_EXPONENT_RANGE;
    const path =
      connectingPath(graph, homes, random) ??
      randomWalk(graph, start, options.runLengthMeters * TRADE_ROUTE_LENGTH_FACTOR, random);
    const bandwidth = bandwidthFromExponent(exponent);
    tradeRoutes.push({
      id,
      path,
      segments: tradeSegments(path, exponent, options.bandwidthVariation, segmentRandom),
      bandwidth,
      bandwidthShare: shareFromExponent(exponent),
      shipments: randomShipments(bandwidth, players.length, random),
    });
  }

  return { players, runs: runs.filter((run) => run.path.length > 1), tradeRoutes };
}

function bandwidthFromExponent(exponent: number): number {
  return Math.round(10 ** exponent / BANDWIDTH_ROUNDING) * BANDWIDTH_ROUNDING;
}

function shareFromExponent(exponent: number): number {
  return (exponent - MIN_BANDWIDTH_EXPONENT) / BANDWIDTH_EXPONENT_RANGE;
}

function tradeSegments(path: readonly LngLat[], narrowestExponent: number, variation: number, random: Random): TradeSegment[] {
  const pieces = splitPath(path, TRADE_SEGMENT_METERS);
  const narrowestPiece = pickIndex(random, pieces.length);
  const headroom = MIN_BANDWIDTH_EXPONENT + BANDWIDTH_EXPONENT_RANGE - narrowestExponent;
  return pieces.map((piece, index) => {
    const extra = index === narrowestPiece ? 0 : random() * variation * headroom;
    const exponent = narrowestExponent + extra;
    return { path: piece, bandwidth: bandwidthFromExponent(exponent), bandwidthShare: shareFromExponent(exponent) };
  });
}

function splitPath(path: readonly LngLat[], pieceMeters: number): LngLat[][] {
  const pieces: LngLat[][] = [];
  let piece: LngLat[] = [];
  let length = 0;
  for (const point of path) {
    const previous = piece[piece.length - 1];
    if (previous) length += distanceMeters(previous, point);
    piece.push(point);
    if (length < pieceMeters) continue;
    pieces.push(piece);
    piece = [point];
    length = 0;
  }
  if (piece.length > 1 || pieces.length === 0) pieces.push(piece);
  return pieces;
}

function connectingPath(graph: RoadGraph, homes: readonly number[], random: Random): LngLat[] | undefined {
  const distinctHomes = [...new Set(homes)];
  if (distinctHomes.length < 2) return undefined;
  const fromIndex = pickIndex(random, distinctHomes.length);
  const offset = 1 + pickIndex(random, distinctHomes.length - 1);
  const from = distinctHomes[fromIndex] as number;
  const to = distinctHomes[(fromIndex + offset) % distinctHomes.length] as number;
  return shortestPath(graph, from, to);
}

export function usedBandwidth(route: TradeRoute): number {
  return route.shipments.reduce((sum, shipment) => sum + shipment.amount, 0);
}

function randomShipments(bandwidth: number, playerCount: number, random: Random): Shipment[] {
  const target = bandwidth * (MIN_USAGE + random() * USAGE_RANGE);
  const shipments: Shipment[] = [];
  let used = 0;
  while (playerCount > 0) {
    const amount = MIN_SHIPMENT + Math.round((random() * SHIPMENT_RANGE) / SHIPMENT_ROUNDING) * SHIPMENT_ROUNDING;
    const isFirst = shipments.length === 0;
    if (!isFirst && used + amount > target) break;
    shipments.push({
      ownerId: isFirst ? YOUR_PLAYER_ID : pickIndex(random, playerCount),
      resource: RESOURCES[pickIndex(random, RESOURCES.length)] as Resource,
      amount,
    });
    used += amount;
  }
  return shipments;
}
