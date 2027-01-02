import { getHexagonAreaAvg, getHexagonEdgeLengthAvg } from "h3-js";
import type { Bounds, LngLat } from "../types.ts";

const EARTH_CIRCUMFERENCE_METERS = 40_075_016.686;
const TILE_PIXELS = 512;
const KILOMETERS_PER_DEGREE = 111.32;
const RADIANS_PER_DEGREE = Math.PI / 180;
const COARSEST_RESOLUTION = 5;

export function hexEdgePixels(resolution: number, zoom: number, latitude: number): number {
  const metersPerPixel =
    (EARTH_CIRCUMFERENCE_METERS * Math.cos(latitude * RADIANS_PER_DEGREE)) /
    (TILE_PIXELS * 2 ** zoom);
  return getHexagonEdgeLengthAvg(resolution, "m") / metersPerPixel;
}

export function readableResolution(
  finest: number,
  zoom: number,
  latitude: number,
  minEdgePixels: number,
): number {
  let resolution = finest;
  while (
    resolution > COARSEST_RESOLUTION &&
    hexEdgePixels(resolution, zoom, latitude) < minEdgePixels
  ) {
    resolution--;
  }
  return resolution;
}

export function hexCount([west, south, east, north]: Bounds, resolution: number): number {
  const middle = ((south + north) / 2) * RADIANS_PER_DEGREE;
  const width = (east - west) * KILOMETERS_PER_DEGREE * Math.cos(middle);
  const height = (north - south) * KILOMETERS_PER_DEGREE;
  return (width * height) / getHexagonAreaAvg(resolution, "km2");
}

export function padded([west, south, east, north]: Bounds, share: number): Bounds {
  const width = (east - west) * share;
  const height = (north - south) * share;
  return [west - width, south - height, east + width, north + height];
}

export function containsBounds(outer: Bounds, inner: Bounds): boolean {
  return (
    outer[0] <= inner[0] && outer[1] <= inner[1] && outer[2] >= inner[2] && outer[3] >= inner[3]
  );
}

export function boundsAround(points: readonly LngLat[]): [number, number, number, number] {
  const longitudes = points.map(([longitude]) => longitude);
  const latitudes = points.map(([, latitude]) => latitude);
  return [
    Math.min(...longitudes),
    Math.min(...latitudes),
    Math.max(...longitudes),
    Math.max(...latitudes),
  ];
}
