import { padded } from "../board/resolution.ts";
import type { Bounds } from "../types.ts";

interface TerritoryBox {
  readonly bounds: Bounds;
  readonly resolution: number;
}

const DETAIL_LEVELS = [
  { resolution: 11, maxSideDegrees: 0.25 },
  { resolution: 9, maxSideDegrees: 3 },
  { resolution: 7, maxSideDegrees: 20 },
] as const;
const PADDING = 0.25;

export function territoryBox(view: Bounds): TerritoryBox {
  const bounds = padded(view, PADDING);
  const level = DETAIL_LEVELS.find(({ maxSideDegrees }) => longestSide(bounds) <= maxSideDegrees);
  if (level) return { bounds, resolution: level.resolution };
  const { resolution, maxSideDegrees } = DETAIL_LEVELS[2];
  return { bounds: limited(view, maxSideDegrees), resolution };
}

function longestSide([west, south, east, north]: Bounds): number {
  return Math.max(east - west, north - south);
}

function limited([west, south, east, north]: Bounds, side: number): Bounds {
  const width = Math.min(east - west, side) / 2;
  const height = Math.min(north - south, side) / 2;
  const longitude = (west + east) / 2;
  const latitude = (south + north) / 2;
  return [longitude - width, latitude - height, longitude + width, latitude + height];
}
