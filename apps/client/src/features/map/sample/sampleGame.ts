import { gridDisk, gridPathCells, latLngToCell } from "h3-js";
import type { Places, PublicPlayer, Territory, Trade, TradeRoute } from "../../../shared/api/types.ts";
import type { GameArea } from "../board/area.ts";
import { hexCenter } from "../board/features.ts";
import { FINEST_RESOLUTION, type LngLat } from "../types.ts";
import { type Random, seededRandom } from "./random.ts";

export interface SampleGame {
  readonly territory: Territory;
  readonly places: Places;
  readonly trade: Trade;
}

const SEED = 11;
const RIVAL_NAMES = ["Bára", "Kuba", "Ivana", "Tomáš", "Eliška", "Petr", "Nikol", "Marek", "Jitka"];
const HEXES_PER_PLAYER = 900;
const YOUR_HEXES = 1300;
const SPREAD_RINGS = 36;
const FULL_STRENGTH_PERCENT = 300;
const ROUTE_TARGETS = [2, 5, 7];
const CAPACITY_RANGE = [20, 120] as const;
const CAPACITY_STRETCH_HEXES = 9;
const HOUR_MS = 3_600_000;
const POINT_NAMES = ["Zlínský zámek", "Rozhledna Tlustá hora", "Památník T. Bati", "Mrakodrap 21"];

export function sampleGame(area: GameArea, center: LngLat, nowMs: number): SampleGame {
  const random = seededRandom(SEED);
  const roads = roadCells(area, center);
  const players = [samplePlayer(0, "Aneta"), ...RIVAL_NAMES.map((name, i) => samplePlayer(i + 1, name))];
  const homes = pickHomes(roads, center, players.length, random);
  const owners = growTerritories(homes, random);
  const territory: Territory = {
    resolution: FINEST_RESOLUTION,
    owners: players.map((owner, index) => ({
      owner,
      hexes: [...owners].flatMap(([cell, player]): [string, number][] =>
        player === index ? [[cell, Math.ceil(random() * FULL_STRENGTH_PERCENT)]] : [],
      ),
    })),
  };
  const routes = ROUTE_TARGETS.flatMap((target) => {
    const cells = roadPath(roads, homes[0] as string, homes[target] as string);
    return cells ? [sampleRoute(players[target] as PublicPlayer, cells, random)] : [];
  });
  return {
    territory,
    places: {
      bases: players.map((owner, index) => ({ owner, hex: homes[index] as string })),
      strategicPoints: POINT_NAMES.map((name, index) => samplePoint(name, index, roads, players, random)),
    },
    trade: sampleTrade(routes, homes[0] as string, nowMs),
  };
}

function samplePlayer(index: number, name: string): PublicPlayer {
  return { playerId: `sample-${index}`, number: index + 1, name, isMe: index === 0 };
}

function roadCells(area: GameArea, [longitude, latitude]: LngLat): Set<string> {
  const around = new Set(gridDisk(latLngToCell(latitude, longitude, FINEST_RESOLUTION), SPREAD_RINGS * 2));
  const cells = new Set<string>();
  for (const { geometry, properties } of area.roads.features) {
    if (geometry.type !== "LineString" || properties.roadClass === "path") continue;
    const path = geometry.coordinates.map(([x, y]) => latLngToCell(y, x, FINEST_RESOLUTION));
    path.forEach((cell, index) => {
      if (!around.has(cell)) return;
      for (const between of gridPathCells(path[index - 1] ?? cell, cell)) cells.add(between);
    });
  }
  return cells;
}

function pickHomes(roads: ReadonlySet<string>, center: LngLat, count: number, random: Random): string[] {
  const start = latLngToCell(center[1], center[0], FINEST_RESOLUTION);
  const first = gridDisk(start, 8).find((cell) => roads.has(cell)) ?? start;
  const homes = [first];
  const candidates = [...roads];
  const taken = new Set(gridDisk(first, 22));
  while (homes.length < count) {
    const home = candidates[Math.floor(random() * candidates.length)] as string;
    if (taken.has(home)) continue;
    homes.push(home);
    for (const cell of gridDisk(home, 14)) taken.add(cell);
  }
  return homes;
}

function growTerritories(homes: readonly string[], random: Random): Map<string, number> {
  const owners = new Map<string, number>(homes.map((home, index) => [home, index]));
  const edges = homes.map((home) => [home]);
  const sizes = homes.map(() => 1);
  for (let step = 0; step < HEXES_PER_PLAYER * homes.length * 2; step++) {
    const player = step % homes.length;
    const edge = edges[player] as string[];
    if (edge.length === 0 || (sizes[player] ?? 0) >= (player === 0 ? YOUR_HEXES : HEXES_PER_PLAYER)) continue;
    const reach = Math.floor(random() ** 1.6 * edge.length);
    const cell = edge[reach] as string;
    const free = gridDisk(cell, 1).filter((neighbour) => !owners.has(neighbour));
    if (free.length === 0) edge.splice(reach, 1);
    for (const neighbour of free) {
      owners.set(neighbour, player);
      edge.push(neighbour);
      sizes[player] = (sizes[player] ?? 0) + 1;
    }
  }
  return owners;
}

function roadPath(roads: ReadonlySet<string>, from: string, to: string): string[] | undefined {
  const cameFrom = new Map<string, string>([[from, from]]);
  const queue = [from];
  for (const cell of queue) {
    if (cell === to) break;
    for (const neighbour of gridDisk(cell, 1)) {
      if (cameFrom.has(neighbour) || !roads.has(neighbour)) continue;
      cameFrom.set(neighbour, cell);
      queue.push(neighbour);
    }
  }
  if (!cameFrom.has(to)) return undefined;
  const path = [to];
  while (path[0] !== from) path.unshift(cameFrom.get(path[0] as string) as string);
  return path;
}

function sampleRoute(owner: PublicPlayer, cells: readonly string[], random: Random): TradeRoute {
  const [lowest, highest] = CAPACITY_RANGE;
  let capacity = highest;
  const hexes = cells.map((cell, index): [string, number] => {
    if (index % CAPACITY_STRETCH_HEXES === 0) capacity = lowest + random() * (highest - lowest);
    return [cell, Math.round(capacity)];
  });
  const narrowest = Math.min(...hexes.map(([, hexCapacity]) => hexCapacity));
  return {
    routeId: `route-${owner.number}`,
    destination: { type: "base", owner },
    lengthMeters: cells.length * 43,
    hexes,
    capacityPerDay: narrowest,
    freeCapacityToday: Math.round(narrowest / 2),
  };
}

function samplePoint(
  name: string,
  index: number,
  roads: ReadonlySet<string>,
  players: readonly PublicPlayer[],
  random: Random,
): Places["strategicPoints"][number] {
  const cells = [...roads];
  const [longitude, latitude] = hexCenter(cells[Math.floor(random() * cells.length)] as string);
  return {
    pointId: `point-${index}`,
    name,
    longitude,
    latitude,
    owner: index === 0 ? null : (players[index - 1] ?? null),
    level: index === 0 ? 0 : index,
  };
}

function sampleTrade(routes: readonly TradeRoute[], baseHex: string, nowMs: number): Trade {
  return {
    goods: 340,
    goodsPerDay: 130,
    storageLimit: 1000,
    baseHex,
    canMoveBaseAtMs: null,
    routes,
    shipments: routes.map(({ routeId }, index) => ({
      shipmentId: `shipment-${index}`,
      routeId,
      amount: 40 + index * 15,
      departedAtMs: nowMs - (index + 1) * HOUR_MS,
      arrivesAtMs: nowMs + (index + 2) * HOUR_MS,
    })),
  };
}
