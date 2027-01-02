import { featureCollection, type LabFeature, type LabFeatureCollection } from "./geo.ts";
import { cellFeature, pathCells } from "./hexes.ts";
import type { TradeRoute } from "./scenario.ts";
import { FULL_TILE, type TileShape } from "./shapes.ts";

interface TradeCell {
  routeId: number;
  bandwidth: number;
  share: number;
  yours: number;
}

const MIN_TRADE_HEX_SCALE = 0.3;

export function tradeRouteFeatures(
  routes: readonly TradeRoute[],
  resolution: number,
  isSizedByBandwidth = false,
  shape: TileShape = FULL_TILE,
): { lines: LabFeatureCollection; cells: LabFeatureCollection } {
  const lines: LabFeature[] = [];
  const widestByCell = new Map<string, TradeCell>();
  for (const route of routes) {
    for (const segment of route.segments) {
      const properties = {
        routeId: route.id,
        bandwidth: segment.bandwidth,
        share: segment.bandwidthShare,
        yours: route.isYours ? 1 : 0,
      };
      lines.push({ type: "Feature", geometry: { type: "LineString", coordinates: segment.path }, properties });
      for (const cell of pathCells(segment.path, resolution)) {
        if (isDrawnAbove(properties, widestByCell.get(cell))) widestByCell.set(cell, properties);
      }
    }
  }
  const cells = [...widestByCell].map(([cell, properties]) => {
    const scale = isSizedByBandwidth ? MIN_TRADE_HEX_SCALE + (1 - MIN_TRADE_HEX_SCALE) * properties.share : 1;
    return cellFeature(cell, { ...properties }, { ...shape, scale: scale * shape.scale });
  });
  return { lines: featureCollection(lines), cells: featureCollection(cells) };
}

function isDrawnAbove(candidate: TradeCell, current: TradeCell | undefined): boolean {
  if (!current) return true;
  if (candidate.yours !== current.yours) return candidate.yours > current.yours;
  return candidate.bandwidth > current.bandwidth;
}
