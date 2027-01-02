import { cellsToMultiPolygon, cellToChildrenSize, cellToParent } from "h3-js";
import type { OwnerTerritory, Territory } from "../../../shared/api/types.ts";
import type { MapTheme } from "../../../shared/theme/types.ts";
import { FINEST_RESOLUTION, type LngLat } from "../types.ts";
import { collect, type MapFeature, type MapFeatures } from "./features.ts";
import { territoryOutline } from "./outline.ts";
import type { ColorSlots } from "./ownerColors.ts";
import { ownerColor } from "./strength.ts";

const MIN_CLAIMED_SHARE = 0.5;

interface HexShare {
  readonly count: number;
  readonly territory: OwnerTerritory;
}

export function territoryFeatures(
  territory: Territory,
  resolution: number,
  slots: ColorSlots,
  theme: MapTheme,
): MapFeatures {
  const features = [...cellsByOwner(territory, resolution)].flatMap(
    ([{ owner }, cells]): MapFeature[] => {
      const style = owner.isMe ? theme.you : theme.rivals;
      const areas = cellsToMultiPolygon(cells, true) as LngLat[][][];
      const color = owner.isMe ? theme.you.color : ownerColor(theme, slots.get(owner.number) ?? 0);
      return areas.map((area) => {
        const { rings, glowShare } = territoryOutline(area, cells[0] as string);
        return {
          type: "Feature",
          geometry: { type: "Polygon", coordinates: rings },
          properties: {
            isMe: owner.isMe,
            color,
            glowShare,
            fillOpacity: style.fillOpacity,
            borderWidth: style.borderWidth,
          },
        };
      });
    },
  );
  return collect(features.sort((first, second) => rank(first) - rank(second)));
}

export function cellsByOwner(
  territory: Territory,
  resolution: number,
): Map<OwnerTerritory, string[]> {
  const cells = new Map<OwnerTerritory, string[]>();
  for (const [cell, { territory: owner }] of leaders(territory, resolution)) {
    const owned = cells.get(owner);
    if (owned) owned.push(cell);
    else cells.set(owner, [cell]);
  }
  return cells;
}

function leaders(territory: Territory, resolution: number): Map<string, HexShare> {
  const isFinest = territory.resolution === FINEST_RESOLUTION;
  const shown = Math.min(resolution, territory.resolution);
  const claimed = new Map<string, number>();
  const leading = new Map<string, HexShare>();
  for (const owner of territory.owners) {
    const counts = new Map<string, number>();
    for (const [cell, amount] of owner.hexes) {
      const parent = shown === territory.resolution ? cell : cellToParent(cell, shown);
      counts.set(parent, (counts.get(parent) ?? 0) + (isFinest ? 1 : amount));
    }
    for (const [cell, count] of counts) {
      claimed.set(cell, (claimed.get(cell) ?? 0) + count);
      if (count > (leading.get(cell)?.count ?? 0)) leading.set(cell, { count, territory: owner });
    }
  }
  for (const [cell, { territory: owner }] of leading) {
    const share = (claimed.get(cell) ?? 0) / cellToChildrenSize(cell, FINEST_RESOLUTION);
    if (share <= MIN_CLAIMED_SHARE && !owner.owner.isMe) leading.delete(cell);
  }
  return leading;
}

function rank({ properties }: MapFeature): number {
  return properties.isMe ? 1 : 0;
}
