import { cellToParent, getResolution } from "h3-js";
import type { Shipment, TradeRoute } from "../../../shared/api/types.ts";
import type { MapTheme } from "../../../shared/theme/types.ts";
import type { LngLat } from "../types.ts";
import { between, collect, hexCenter, hexFeature, type MapFeatures } from "./features.ts";

const TRADE_ROUNDING = 0.6;

interface ShownHex {
  readonly routeId: string;
  readonly capacity: number;
}

export function tradeFeatures(
  routes: readonly TradeRoute[],
  resolution: number,
  { minSize, maxSize }: MapTheme["trade"],
): MapFeatures {
  const hexes = new Map<string, ShownHex>();
  for (const { routeId, hexes: routeHexes } of routes) {
    for (const [cell, capacity] of routeHexes) {
      const shown = getResolution(cell) > resolution ? cellToParent(cell, resolution) : cell;
      if (capacity > (hexes.get(shown)?.capacity ?? -1)) hexes.set(shown, { routeId, capacity });
    }
  }
  const widest = Math.max(1, ...[...hexes.values()].map(({ capacity }) => capacity));
  return collect(
    [...hexes].map(([cell, { routeId, capacity }]) => {
      const scale = minSize + (maxSize - minSize) * (capacity / widest);
      return hexFeature(cell, { routeId }, { scale, rounding: TRADE_ROUNDING });
    }),
  );
}

export function shipmentPosition(
  { departedAtMs, arrivesAtMs }: Shipment,
  route: TradeRoute,
  nowMs: number,
): LngLat | undefined {
  const duration = Math.max(1, arrivesAtMs - departedAtMs);
  const progress = Math.min(1, Math.max(0, (nowMs - departedAtMs) / duration));
  const along = progress * (route.hexes.length - 1);
  const index = Math.floor(along);
  const start = route.hexes[index];
  if (!start) return undefined;
  const end = route.hexes[index + 1] ?? start;
  return between(hexCenter(start[0]), hexCenter(end[0]), along - index);
}
