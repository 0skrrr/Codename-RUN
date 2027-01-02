import type { Places, Territory, Trade } from "../../shared/api/types.ts";

export type LngLat = [longitude: number, latitude: number];
export type Bounds = readonly [west: number, south: number, east: number, north: number];

export interface PackedArea {
  readonly formatVersion: number;
  readonly terrain: Readonly<Record<string, string>>;
  readonly roads: readonly (readonly [roadClass: number, name: string, ...deltas: number[]])[];
}

export const FINEST_RESOLUTION = 11;
export const NO_TERRITORY: Territory = { resolution: FINEST_RESOLUTION, owners: [] };
export const NO_PLACES: Places = { bases: [], strategicPoints: [] };
export const NO_TRADE: Pick<Trade, "routes" | "shipments"> = { routes: [], shipments: [] };
