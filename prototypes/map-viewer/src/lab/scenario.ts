import type { LngLat } from "./geo.ts";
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

export interface TradeRoute {
  id: number;
  path: LngLat[];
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
}

export const PLAYER_COLORS = [
  "#e63946",
  "#1d70b8",
  "#2a9d8f",
  "#f4a261",
  "#8338ec",
  "#ffbe0b",
  "#06d6a0",
  "#ff006e",
] as const;

const GOLDEN_ANGLE_DEGREES = 137.508;
const GENERATED_SATURATION = 65;
const GENERATED_LIGHTNESS = 50;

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

export function generateScenario(graph: RoadGraph, options: ScenarioOptions): Scenario {
  const random = seededRandom(options.seed);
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
    const bandwidth = Math.round(10 ** exponent / BANDWIDTH_ROUNDING) * BANDWIDTH_ROUNDING;
    tradeRoutes.push({
      id,
      path,
      bandwidth,
      bandwidthShare: (exponent - MIN_BANDWIDTH_EXPONENT) / BANDWIDTH_EXPONENT_RANGE,
      shipments: randomShipments(bandwidth, players.length, random),
    });
  }

  return { players, runs: runs.filter((run) => run.path.length > 1), tradeRoutes };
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
