export type LngLat = [longitude: number, latitude: number];
export type Bounds = readonly [west: number, south: number, east: number, north: number];

export interface PackedArea {
  readonly formatVersion: number;
  readonly terrain: Readonly<Record<string, string>>;
  readonly roads: readonly (readonly [roadClass: number, name: string, ...deltas: number[]])[];
}

export interface Landowner {
  readonly id: string;
  readonly isYou: boolean;
}

export interface OwnedHex {
  readonly cell: string;
  readonly ownerId: string;
}

export interface Territory {
  readonly owners: readonly Landowner[];
  readonly hexes: readonly OwnedHex[];
}

export interface TradeRoute {
  readonly id: string;
  readonly isYours: boolean;
  readonly hexes: readonly { readonly cell: string; readonly capacity: number }[];
}

export interface Shipment {
  readonly id: string;
  readonly cells: readonly string[];
  readonly travelledMeters: number;
  readonly metersPerHour: number;
  readonly atMs: number;
}

export interface Base {
  readonly cell: string;
  readonly isYours: boolean;
}

export interface Trade {
  readonly routes: readonly TradeRoute[];
  readonly shipments: readonly Shipment[];
  readonly bases: readonly Base[];
}

export const NO_TERRITORY: Territory = { owners: [], hexes: [] };
export const NO_TRADE: Trade = { routes: [], shipments: [], bases: [] };
