import { latLngToCell } from "h3-js";
import type {
  OwnedHex,
  OwnerTerritory,
  Places,
  PublicPlayer,
  RouteHex,
  Shipment,
  Territory,
  Trade,
  TradeRoute,
} from "../../../../apps/client/src/shared/api/types.ts";
import { cumulativeDistances, distanceMeters, type LngLat } from "../lab/geo.ts";
import { pathCells } from "../lab/hexes.ts";
import { pickIndex, seededRandom, type Random } from "../lab/random.ts";
import { pickStartVertex, shortestPath, type RoadGraph } from "../lab/roadGraph.ts";
import { captureTerritory, type CaptureRules, type FinishedDemoRun, type OwnedHexState } from "./capture.ts";
import { strategicPoints } from "./strategicPoints.ts";

export interface DemoTown {
  territory: Territory;
  places: Places;
  trade: Trade;
}

export interface TradeRules {
  capacityPerRun: number;
  maxCapacity: number;
  goodsPerHexPerDay: number;
  storageLimit: number;
  speedKmh: number;
}

export interface DemoTownOptions {
  seed: number;
  players: number;
  runsPerPlayer: number;
  loopRadiusMeters: number;
  tradeRoutes: number;
  nowMs: number;
  rules: CaptureRules & TradeRules;
}

const LOOP_CORNERS = 4;
const LOOP_RADIUS_VARIATION = 0.5;
const METERS_PER_DEGREE_OF_LATITUDE = 111_320;
const DEGREES_TO_RADIANS = Math.PI / 180;
const TRADE_STRETCH_HEXES = 12;
const SHIPMENT_PROGRESS = 0.5;
const METERS_PER_KILOMETER = 1_000;
const MS_PER_HOUR = 3_600_000;
const SHIPMENT_SHARE = 0.5;

export function buildDemoTown(graph: RoadGraph, options: DemoTownOptions): DemoTown {
  const random = seededRandom(options.seed);
  const players = Array.from({ length: options.players }, (_, index) => demoPlayer(index + 1));
  const homes = players.map(() => pickStartVertex(graph, random)).filter((home) => home !== undefined);
  const runs = interleavedRuns(graph, homes, options, random);
  const owned = captureTerritory(runs, options.rules);
  const territory = { resolution: options.rules.resolution, owners: groupByOwner(owned, players) };
  const bases = players.flatMap((owner, index) => {
    const home = graph.positions[homes[index] ?? -1];
    return home ? [{ owner, hex: hexAt(home, options.rules.resolution) }] : [];
  });
  const places: Places = { bases, strategicPoints: strategicPoints(owned, players, options.rules.resolution) };
  const myHexes = territory.owners.find(({ owner }) => owner.isMe)?.hexes.length ?? 0;
  return { territory, places, trade: demoTrade(graph, homes, players, myHexes, options, random) };
}

function demoPlayer(number: number): PublicPlayer {
  return { playerId: `demo-player-${number}`, number, name: null, isMe: number === 1 };
}

function interleavedRuns(graph: RoadGraph, homes: readonly number[], options: DemoTownOptions, random: Random): FinishedDemoRun[] {
  const rounds = Array.from({ length: options.runsPerPlayer }, () =>
    homes.map((home, index) => ({ ownerNumber: index + 1, path: loopRun(graph, home, options.loopRadiusMeters, random) })),
  );
  return rounds.flat().filter((run) => run.path.length > 1);
}

function loopRun(graph: RoadGraph, home: number, radiusMeters: number, random: Random): LngLat[] {
  const start = graph.positions[home] as LngLat;
  const turn = random() * 2 * Math.PI;
  const radius = radiusMeters * (1 - LOOP_RADIUS_VARIATION * random());
  const center = offset(start, turn, radius);
  const corners = Array.from({ length: LOOP_CORNERS - 1 }, (_, index) => {
    const angle = turn + Math.PI + ((index + 1) * 2 * Math.PI) / LOOP_CORNERS;
    return nearestVertex(graph, offset(center, angle, radius));
  });
  const stops = [home, ...corners, home];
  return stops.slice(1).flatMap((stop, index) => shortestPath(graph, stops[index] as number, stop) ?? []);
}

function offset([longitude, latitude]: LngLat, angle: number, meters: number): LngLat {
  const degrees = meters / METERS_PER_DEGREE_OF_LATITUDE;
  return [
    longitude + (Math.cos(angle) * degrees) / Math.cos(latitude * DEGREES_TO_RADIANS),
    latitude + Math.sin(angle) * degrees,
  ];
}

function nearestVertex(graph: RoadGraph, target: LngLat): number {
  let nearest = 0;
  let nearestMeters = Number.POSITIVE_INFINITY;
  graph.positions.forEach((position, index) => {
    const meters = distanceMeters(position, target);
    if (meters >= nearestMeters || (graph.neighbors[index]?.length ?? 0) < 2) return;
    nearest = index;
    nearestMeters = meters;
  });
  return nearest;
}

function groupByOwner(owned: ReadonlyMap<string, OwnedHexState>, players: readonly PublicPlayer[]): OwnerTerritory[] {
  const territories = players.map((owner) => ({ owner, hexes: [] as OwnedHex[] }));
  for (const [hex, { ownerNumber, strengthPercent }] of owned) {
    territories[ownerNumber - 1]?.hexes.push([hex, strengthPercent]);
  }
  return territories.filter(({ hexes }) => hexes.length > 0);
}

function demoTrade(
  graph: RoadGraph,
  homes: readonly number[],
  players: readonly PublicPlayer[],
  myHexes: number,
  options: DemoTownOptions,
  random: Random,
): Trade {
  const home = homes[0];
  const routes = players.slice(1, options.tradeRoutes + 1).flatMap((owner, index) => {
    const path = home === undefined ? undefined : shortestPath(graph, home, homes[index + 1] ?? home);
    return path && path.length > 1 ? [demoRoute(path, owner, options.rules, random)] : [];
  });
  return {
    goods: Math.round(options.rules.storageLimit * SHIPMENT_SHARE),
    goodsPerDay: myHexes * options.rules.goodsPerHexPerDay,
    storageLimit: options.rules.storageLimit,
    baseHex: home === undefined ? null : hexAt(graph.positions[home] as LngLat, options.rules.resolution),
    canMoveBaseAtMs: null,
    routes,
    shipments: routes.map((route) => demoShipment(route, options)),
  };
}

function demoRoute(path: readonly LngLat[], owner: PublicPlayer, rules: CaptureRules & TradeRules, random: Random): TradeRoute {
  const maxRuns = Math.max(1, Math.floor(rules.maxCapacity / rules.capacityPerRun));
  let capacity = rules.capacityPerRun;
  const hexes = [...new Set(pathCells(path, rules.resolution))].map((hex, index): RouteHex => {
    if (index % TRADE_STRETCH_HEXES === 0) capacity = rules.capacityPerRun * (1 + pickIndex(random, maxRuns));
    return [hex, capacity];
  });
  const capacityPerDay = Math.min(...hexes.map(([, hexCapacity]) => hexCapacity));
  return {
    routeId: `demo-route-${owner.number}`,
    destination: { type: "base", owner },
    lengthMeters: Math.round(cumulativeDistances(path).at(-1) ?? 0),
    hexes,
    capacityPerDay,
    freeCapacityToday: capacityPerDay - shipmentAmount(capacityPerDay),
  };
}

function demoShipment(route: TradeRoute, { nowMs, rules }: DemoTownOptions): Shipment {
  const travelMs = (route.lengthMeters / METERS_PER_KILOMETER / rules.speedKmh) * MS_PER_HOUR;
  return {
    shipmentId: `demo-shipment-${route.routeId}`,
    routeId: route.routeId,
    amount: shipmentAmount(route.capacityPerDay),
    departedAtMs: Math.round(nowMs - travelMs * SHIPMENT_PROGRESS),
    arrivesAtMs: Math.round(nowMs + travelMs * (1 - SHIPMENT_PROGRESS)),
  };
}

function shipmentAmount(capacityPerDay: number): number {
  return Math.round(capacityPerDay * SHIPMENT_SHARE);
}

function hexAt([longitude, latitude]: LngLat, resolution: number): string {
  return latLngToCell(latitude, longitude, resolution);
}
