import { cellToBoundary, gridDisk, polygonToCells } from "h3-js";
import type { LngLat } from "../lab/geo.ts";
import { pathCells } from "../lab/hexes.ts";

export interface OwnedHexState {
  ownerNumber: number;
  strengthPercent: number;
}

export interface FinishedDemoRun {
  ownerNumber: number;
  path: readonly LngLat[];
}

export interface CaptureRules {
  maxStrength: number;
  maxLoopHexes: number;
  resolution: number;
}

const FULL_STEP_PERCENT = 100;

export function captureTerritory(runs: readonly FinishedDemoRun[], rules: CaptureRules): Map<string, OwnedHexState> {
  const owned = new Map<string, OwnedHexState>();
  for (const run of runs) {
    const visited = new Set(pathCells(run.path, rules.resolution));
    const unownedInside = enclosedHexes(visited, rules.resolution).filter((hex) => !owned.has(hex));
    const claimed = [...visited, ...unownedInside.slice(0, rules.maxLoopHexes)];
    for (const hex of claimed) owned.set(hex, pass(owned.get(hex), run.ownerNumber, rules.maxStrength));
  }
  return owned;
}

export function pass(before: OwnedHexState | undefined, ownerNumber: number, maxStrength: number): OwnedHexState {
  if (!before) return { ownerNumber, strengthPercent: FULL_STEP_PERCENT };
  if (before.ownerNumber === ownerNumber) {
    return { ownerNumber, strengthPercent: Math.min(before.strengthPercent + FULL_STEP_PERCENT, maxStrength * FULL_STEP_PERCENT) };
  }
  const remaining = before.strengthPercent - FULL_STEP_PERCENT;
  return remaining > 0 ? { ...before, strengthPercent: remaining } : { ownerNumber, strengthPercent: FULL_STEP_PERCENT };
}

export function enclosedHexes(walls: ReadonlySet<string>, resolution: number): string[] {
  const box = surroundingBox([...walls].flatMap((hex) => cellToBoundary(hex, true) as LngLat[]));
  const unreached = new Set(polygonToCells([box], resolution, true).filter((hex) => !walls.has(hex)));
  const edge = [...unreached].filter((hex) => gridDisk(hex, 1).some((next) => !unreached.has(next) && !walls.has(next)));
  for (const hex of edge) unreached.delete(hex);
  spread(edge, unreached);
  return spread([...walls], unreached);
}

function spread(from: readonly string[], unreached: Set<string>): string[] {
  const reached: string[] = [];
  const queue = [...from];
  for (const hex of queue) {
    for (const next of gridDisk(hex, 1)) {
      if (!unreached.delete(next)) continue;
      reached.push(next);
      queue.push(next);
    }
  }
  return reached;
}

function surroundingBox(points: readonly LngLat[]): LngLat[] {
  const longitudes = points.map(([longitude]) => longitude);
  const latitudes = points.map(([, latitude]) => latitude);
  const [west, east] = [Math.min(...longitudes), Math.max(...longitudes)];
  const [south, north] = [Math.min(...latitudes), Math.max(...latitudes)];
  return [
    [west, south],
    [east, south],
    [east, north],
    [west, north],
    [west, south],
  ];
}
