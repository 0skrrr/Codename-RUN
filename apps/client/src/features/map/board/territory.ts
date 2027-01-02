import { cellsToMultiPolygon, cellToChildrenSize, cellToParent, getResolution } from "h3-js";
import type { MapTheme } from "../../../shared/theme/types.ts";
import type { LngLat, OwnedHex, Territory } from "../types.ts";
import { collect, smoothRing, type MapFeatures } from "./features.ts";
import type { ColorSlots } from "./ownerColors.ts";

const MIN_CLAIMED_SHARE = 0.5;

export function territoryFeatures(
  territory: Territory,
  resolution: number,
  slots: ColorSlots,
  theme: MapTheme,
): MapFeatures {
  const cellsByOwner = new Map<string, string[]>();
  for (const { cell, ownerId } of simplified(territory.hexes, resolution)) {
    const cells = cellsByOwner.get(ownerId);
    if (cells) cells.push(cell);
    else cellsByOwner.set(ownerId, [cell]);
  }
  return collect(
    territory.owners.flatMap(({ id, isYou }) => {
      const cells = cellsByOwner.get(id);
      if (!cells) return [];
      const areas = cellsToMultiPolygon(cells, true) as LngLat[][][];
      const style = isYou ? theme.you : theme.rivals;
      return [
        {
          type: "Feature" as const,
          geometry: {
            type: "MultiPolygon" as const,
            coordinates: areas.map((rings) => rings.map(smoothRing)),
          },
          properties: {
            isYou,
            color: isYou ? theme.you.color : rivalColor(theme, slots.get(id) ?? 0),
            fillOpacity: style.fillOpacity,
            borderWidth: style.borderWidth,
          },
        },
      ];
    }),
  );
}

export function simplified(hexes: readonly OwnedHex[], resolution: number): readonly OwnedHex[] {
  const finest = hexes[0] && getResolution(hexes[0].cell);
  if (finest === undefined || finest <= resolution) return hexes;
  const countsByParent = new Map<string, Map<string, number>>();
  for (const { cell, ownerId } of hexes) {
    const parent = cellToParent(cell, resolution);
    const counts = countsByParent.get(parent) ?? new Map<string, number>();
    counts.set(ownerId, (counts.get(ownerId) ?? 0) + 1);
    countsByParent.set(parent, counts);
  }
  return [...countsByParent].flatMap(([cell, counts]) => {
    const claimed = [...counts.values()].reduce((sum, count) => sum + count, 0);
    if (claimed / cellToChildrenSize(cell, finest) <= MIN_CLAIMED_SHARE) return [];
    return [{ cell, ownerId: leader(counts) }];
  });
}

function leader(counts: ReadonlyMap<string, number>): string {
  return [...counts].reduce((best, entry) => (entry[1] > best[1] ? entry : best))[0];
}

function rivalColor(theme: MapTheme, slot: number): string {
  return theme.rivals.colors[slot % theme.rivals.colors.length] as string;
}
