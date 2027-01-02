import { cellToParent, getResolution, greatCircleDistance } from "h3-js";
import type { MapTheme } from "../../../shared/theme/types.ts";
import type { LngLat, Shipment, TradeRoute } from "../types.ts";
import { between, collect, hexCenter, hexFeature, type MapFeatures } from "./features.ts";

const TRADE_ROUNDING = 0.6;
const MILLISECONDS_PER_HOUR = 3_600_000;

interface RouteHex {
  readonly routeId: string;
  readonly isYours: boolean;
  readonly capacity: number;
}

export function tradeFeatures(
  routes: readonly TradeRoute[],
  resolution: number,
  trade: MapTheme["trade"],
): MapFeatures {
  const widest = Math.max(1, ...routes.flatMap(({ hexes }) => hexes.map((hex) => hex.capacity)));
  const hexes = new Map<string, RouteHex>();
  for (const { id, isYours, hexes: routeHexes } of routes) {
    for (const { cell, capacity } of routeHexes) {
      const shown = getResolution(cell) > resolution ? cellToParent(cell, resolution) : cell;
      const candidate = { routeId: id, isYours, capacity };
      if (isDrawnAbove(candidate, hexes.get(shown))) hexes.set(shown, candidate);
    }
  }
  return collect(
    [...hexes].map(([cell, { routeId, isYours, capacity }]) =>
      hexFeature(
        cell,
        { routeId, isYours },
        {
          scale: trade.minSize + (trade.maxSize - trade.minSize) * (capacity / widest),
          rounding: TRADE_ROUNDING,
        },
      ),
    ),
  );
}

export function shipmentPosition(
  shipment: Shipment,
  nowMs: number,
  speedFactor: number,
): LngLat | undefined {
  const hours = Math.max(0, nowMs - shipment.atMs) / MILLISECONDS_PER_HOUR;
  let remaining = shipment.travelledMeters + hours * shipment.metersPerHour * speedFactor;
  const centers = shipment.cells.map(hexCenter);
  for (let index = 1; index < centers.length; index++) {
    const start = centers[index - 1] as LngLat;
    const end = centers[index] as LngLat;
    const length = metersBetween(start, end);
    if (remaining <= length) return between(start, end, length === 0 ? 0 : remaining / length);
    remaining -= length;
  }
  return centers[centers.length - 1];
}

function isDrawnAbove(candidate: RouteHex, current: RouteHex | undefined): boolean {
  if (!current) return true;
  if (candidate.isYours !== current.isYours) return candidate.isYours;
  return candidate.capacity > current.capacity;
}

function metersBetween([x1, y1]: LngLat, [x2, y2]: LngLat): number {
  return greatCircleDistance([y1, x1], [y2, x2], "m");
}
