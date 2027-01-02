import { cellToBoundary, cellToLatLng } from "h3-js";
import type { LngLat } from "./geo.ts";

export interface TileShape {
  scale: number;
  rounding: number;
}

export const FULL_TILE: TileShape = { scale: 1, rounding: 0 };

const CORNER_STEPS = 4;
const MAX_CORNER_SHARE = 0.5;
const CUT_SHARE = 0.25;
const HALF = 0.5;
const RELAX_STEPS_PER_PASS = 3;

export function tileRing(cell: string, { scale, rounding }: TileShape): LngLat[] {
  const boundary = cellToBoundary(cell, true) as LngLat[];
  const scaled = scale === 1 ? boundary : scaleRing(boundary, cellToLatLng(cell), scale);
  return rounding === 0 ? scaled : roundCorners(scaled, rounding);
}

export function smoothRing(ring: readonly LngLat[], passes: number): LngLat[] {
  if (passes === 0) return [...ring];
  let relaxed = openRing(ring);
  for (let pass = 0; pass < passes * RELAX_STEPS_PER_PASS; pass++) relaxed = relaxCorners(relaxed);
  return closeRing(cutCorners(relaxed));
}

function relaxCorners(points: readonly LngLat[]): LngLat[] {
  return points.map((point, index) => {
    const previous = points[(index + points.length - 1) % points.length] as LngLat;
    const next = points[(index + 1) % points.length] as LngLat;
    return between(point, between(previous, next, HALF), HALF);
  });
}

function cutCorners(points: readonly LngLat[]): LngLat[] {
  return points.flatMap((point, index) => {
    const next = points[(index + 1) % points.length] as LngLat;
    return [between(point, next, CUT_SHARE), between(point, next, 1 - CUT_SHARE)];
  });
}

function scaleRing(ring: readonly LngLat[], [latitude, longitude]: readonly [number, number], scale: number): LngLat[] {
  return ring.map(([x, y]): LngLat => [longitude + (x - longitude) * scale, latitude + (y - latitude) * scale]);
}

function roundCorners(ring: readonly LngLat[], rounding: number): LngLat[] {
  const corners = openRing(ring);
  const cut = Math.min(1, rounding) * MAX_CORNER_SHARE;
  const rounded = corners.flatMap((corner, index) => {
    const before = between(corner, corners[(index + corners.length - 1) % corners.length] as LngLat, cut);
    const after = between(corner, corners[(index + 1) % corners.length] as LngLat, cut);
    return Array.from({ length: CORNER_STEPS + 1 }, (_, step) => curvePoint(before, corner, after, step / CORNER_STEPS));
  });
  return closeRing(rounded);
}

function curvePoint(start: LngLat, control: LngLat, end: LngLat, progress: number): LngLat {
  return between(between(start, control, progress), between(control, end, progress), progress);
}

function between([x1, y1]: LngLat, [x2, y2]: LngLat, share: number): LngLat {
  return [x1 + (x2 - x1) * share, y1 + (y2 - y1) * share];
}

function openRing(ring: readonly LngLat[]): LngLat[] {
  const first = ring[0];
  const last = ring[ring.length - 1];
  return first && last && first[0] === last[0] && first[1] === last[1] ? ring.slice(0, -1) : [...ring];
}

function closeRing(ring: readonly LngLat[]): LngLat[] {
  return ring[0] ? [...ring, ring[0]] : [];
}
