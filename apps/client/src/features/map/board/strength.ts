import type { Territory } from "../../../shared/api/types.ts";
import type { MapTheme } from "../../../shared/theme/types.ts";
import { type Bounds, FINEST_RESOLUTION, type LngLat } from "../types.ts";
import { collect, hexCenter, hexFeature, type MapFeatures, type TileShape } from "./features.ts";
import type { ColorSlots } from "./ownerColors.ts";

const WEAKEST_OPACITY = 0.12;

export interface PlacedHex {
  readonly cell: string;
  readonly center: LngLat;
  readonly strength: number;
  readonly ownerNumber: number;
  readonly isMe: boolean;
}

export function placeHexes({ resolution, owners }: Territory): PlacedHex[] {
  if (resolution !== FINEST_RESOLUTION) return [];
  return owners.flatMap(({ owner, hexes }) =>
    hexes.map(([cell, strength]) => ({
      cell,
      center: hexCenter(cell),
      strength,
      ownerNumber: owner.number,
      isMe: owner.isMe,
    })),
  );
}

export function strengthFeatures(
  hexes: readonly PlacedHex[],
  [west, south, east, north]: Bounds,
  fullStrength: number,
  slots: ColorSlots,
  theme: MapTheme,
  shape: TileShape,
): MapFeatures {
  const visible = hexes.filter(
    ({ center: [x, y] }) => x >= west && x <= east && y >= south && y <= north,
  );
  return collect(
    visible.map(({ cell, strength, ownerNumber, isMe }) => {
      const share = Math.min(1, strength / fullStrength);
      const strongest = isMe ? theme.you.fillOpacity : theme.rivals.fillOpacity;
      return hexFeature(
        cell,
        {
          color: isMe ? theme.you.color : ownerColor(theme, slots.get(ownerNumber) ?? 0),
          opacity: strongest * (WEAKEST_OPACITY + (1 - WEAKEST_OPACITY) * share),
        },
        shape,
      );
    }),
  );
}

export function ownerColor(theme: MapTheme, slot: number): string {
  return theme.rivals.colors[slot % theme.rivals.colors.length] as string;
}
