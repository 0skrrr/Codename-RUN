import { cellToBoundary, cellToLatLng } from "h3-js";
import type { LngLat } from "../types.ts";

export type Properties = Readonly<Record<string, string | number | boolean>>;

export interface MapFeature {
  readonly type: "Feature";
  readonly geometry:
    | { readonly type: "Point"; readonly coordinates: LngLat }
    | { readonly type: "LineString"; readonly coordinates: LngLat[] }
    | { readonly type: "MultiLineString"; readonly coordinates: LngLat[][] }
    | { readonly type: "Polygon"; readonly coordinates: LngLat[][] }
    | { readonly type: "MultiPolygon"; readonly coordinates: LngLat[][][] };
  readonly properties: Properties;
}

export interface MapFeatures {
  readonly type: "FeatureCollection";
  readonly features: MapFeature[];
}

export interface TileShape {
  readonly scale: number;
  readonly rounding: number;
}

export const FULL_TILE: TileShape = { scale: 1, rounding: 0 };

const CORNER_STEPS = 3;
const MAX_CORNER_SHARE = 0.5;
const CUT_SHARE = 0.25;
const HALF = 0.5;
const RELAX_STEPS = 6;

export function collect(features: MapFeature[]): MapFeatures {
  return { type: "FeatureCollection", features };
}

export function hexFeature(
  cell: string,
  properties: Properties,
  shape: TileShape = FULL_TILE,
): MapFeature {
  return {
    type: "Feature",
    geometry: { type: "Polygon", coordinates: [tileRing(cell, shape)] },
    properties,
  };
}

export function pointFeature(coordinates: LngLat, properties: Properties = {}): MapFeature {
  return { type: "Feature", geometry: { type: "Point", coordinates }, properties };
}

export function hexCenter(cell: string): LngLat {
  const [latitude, longitude] = cellToLatLng(cell);
  return [longitude, latitude];
}

export function between([x1, y1]: LngLat, [x2, y2]: LngLat, share: number): LngLat {
  return [x1 + (x2 - x1) * share, y1 + (y2 - y1) * share];
}

export function smoothRing(ring: readonly LngLat[]): LngLat[] {
  let corners = openRing(ring);
  for (let step = 0; step < RELAX_STEPS; step++) corners = relaxCorners(corners);
  return closeRing(cutCorners(corners));
}

function tileRing(cell: string, { scale, rounding }: TileShape): LngLat[] {
  const boundary = cellToBoundary(cell, true) as LngLat[];
  const center = hexCenter(cell);
  const scaled = scale === 1 ? boundary : boundary.map((corner) => between(center, corner, scale));
  return rounding === 0 ? scaled : roundCorners(scaled, rounding);
}

function roundCorners(ring: readonly LngLat[], rounding: number): LngLat[] {
  const corners = openRing(ring);
  const cut = Math.min(1, rounding) * MAX_CORNER_SHARE;
  return closeRing(
    corners.flatMap((corner, index) => {
      const before = between(corner, cornerAt(corners, index - 1), cut);
      const after = between(corner, cornerAt(corners, index + 1), cut);
      return Array.from({ length: CORNER_STEPS + 1 }, (_, step) =>
        curvePoint(before, corner, after, step / CORNER_STEPS),
      );
    }),
  );
}

function relaxCorners(corners: readonly LngLat[]): LngLat[] {
  return corners.map((corner, index) => {
    const middle = between(cornerAt(corners, index - 1), cornerAt(corners, index + 1), HALF);
    return between(corner, middle, HALF);
  });
}

function cutCorners(corners: readonly LngLat[]): LngLat[] {
  return corners.flatMap((corner, index) => {
    const next = cornerAt(corners, index + 1);
    return [between(corner, next, CUT_SHARE), between(corner, next, 1 - CUT_SHARE)];
  });
}

function curvePoint(start: LngLat, control: LngLat, end: LngLat, progress: number): LngLat {
  return between(between(start, control, progress), between(control, end, progress), progress);
}

function cornerAt(corners: readonly LngLat[], index: number): LngLat {
  return corners[(index + corners.length) % corners.length] as LngLat;
}

function openRing(ring: readonly LngLat[]): LngLat[] {
  const first = ring[0];
  const last = ring[ring.length - 1];
  const isClosed = first && last && first[0] === last[0] && first[1] === last[1];
  return isClosed ? ring.slice(0, -1) : [...ring];
}

function closeRing(ring: readonly LngLat[]): LngLat[] {
  return ring[0] ? [...ring, ring[0]] : [];
}
