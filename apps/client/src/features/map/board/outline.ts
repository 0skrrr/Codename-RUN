import { cellToBoundary } from "h3-js";
import type { LngLat } from "../types.ts";
import { smoothRing } from "./features.ts";

const MAX_RELAX_STEPS = 6;
const RELAX_STEPS_PER_HEX = 3;
const FULL_GLOW_HEXES = 3;
const RADIANS_PER_DEGREE = Math.PI / 180;

export interface Outline {
  readonly rings: LngLat[][];
  readonly glowShare: number;
}

export function territoryOutline(rings: readonly LngLat[][], cell: string): Outline {
  const hex = thickness([cellToBoundary(cell, true) as LngLat[]]);
  return {
    rings: rings.map((ring) => smoothRing(ring, relaxSteps(thickness([ring]) / hex))),
    glowShare: Math.min(1, thickness(rings) / hex / FULL_GLOW_HEXES),
  };
}

function relaxSteps(hexes: number): number {
  return Math.max(0, Math.min(MAX_RELAX_STEPS, Math.round((hexes - 1) * RELAX_STEPS_PER_HEX)));
}

function thickness(rings: readonly (readonly LngLat[])[]): number {
  const [outer = 0, ...holes] = rings.map(ringArea);
  const perimeter = rings.reduce((total, ring) => total + ringLength(ring), 0);
  return holes.reduce((area, hole) => area - hole, outer) / perimeter;
}

function ringArea(ring: readonly LngLat[]): number {
  const [originX = 0, originY = 0] = ring[0] ?? [];
  const doubled = segments(ring).reduce(
    (total, [[x1, y1], [x2, y2]]) =>
      total + (x1 - originX) * (y2 - originY) - (x2 - originX) * (y1 - originY),
    0,
  );
  return (Math.abs(doubled) / 2) * narrowing(originY);
}

function ringLength(ring: readonly LngLat[]): number {
  const share = narrowing(ring[0]?.[1] ?? 0);
  return segments(ring).reduce(
    (total, [[x1, y1], [x2, y2]]) => total + Math.hypot((x2 - x1) * share, y2 - y1),
    0,
  );
}

function segments(ring: readonly LngLat[]): [LngLat, LngLat][] {
  return ring.slice(1).map((end, index) => [ring[index] as LngLat, end]);
}

function narrowing(latitude: number): number {
  return Math.cos(latitude * RADIANS_PER_DEGREE);
}
