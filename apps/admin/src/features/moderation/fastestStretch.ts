import type { ReviewPoint } from "./types.ts";

const EARTH_RADIUS_METERS = 6_371_000;
const WINDOW_MS = 30_000;

export interface Stretch {
  meters: number;
  durationMs: number;
}

export function fastestStretch(points: readonly ReviewPoint[]): Stretch {
  let fastest: Stretch = { meters: 0, durationMs: 1 };
  for (const segment of segments(points)) {
    for (const stretch of stretches(segment)) {
      if (stretch.meters / stretch.durationMs > fastest.meters / fastest.durationMs) fastest = stretch;
    }
  }
  return fastest;
}

function segments(points: readonly ReviewPoint[]): ReviewPoint[][] {
  const found: ReviewPoint[][] = [];
  for (const point of points) {
    const current = found.at(-1);
    if (current && !point.startsSegment) current.push(point);
    else found.push([point]);
  }
  return found;
}

function stretches(segment: readonly ReviewPoint[]): Stretch[] {
  const found: Stretch[] = [];
  let total = 0;
  const passed = segment.map((point, index) => {
    const previous = segment[index - 1];
    if (previous) total += metersBetween(previous, point);
    return { atMs: point.atMs, meters: total };
  });
  let start = 0;
  for (const end of passed) {
    const startsLateEnough = (index: number): boolean =>
      end.atMs - (passed[index]?.atMs ?? end.atMs) >= WINDOW_MS;
    while (startsLateEnough(start + 1)) start++;
    const from = passed[start];
    if (from && startsLateEnough(start)) {
      found.push({ meters: end.meters - from.meters, durationMs: end.atMs - from.atMs });
    }
  }
  return found;
}

function metersBetween(from: ReviewPoint, to: ReviewPoint): number {
  const radians = Math.PI / 180;
  const middle = ((from.latitude + to.latitude) / 2) * radians;
  const east = (to.longitude - from.longitude) * radians * Math.cos(middle);
  const north = (to.latitude - from.latitude) * radians;
  return Math.hypot(east, north) * EARTH_RADIUS_METERS;
}
