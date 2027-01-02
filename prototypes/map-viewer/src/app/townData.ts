export interface PublicPlayer {
  playerId: string;
  number: number;
  name: string | null;
  isMe: boolean;
}

export type OwnedHex = [hex: string, strengthPercent: number];
export type RouteHex = [hex: string, capacity: number];

export interface OwnerTerritory {
  owner: PublicPlayer;
  hexes: OwnedHex[];
}

export interface Territory {
  resolution: number;
  owners: OwnerTerritory[];
}

export interface Places {
  bases: { owner: PublicPlayer; hex: string }[];
  strategicPoints: {
    pointId: string;
    name: string;
    latitude: number;
    longitude: number;
    owner: PublicPlayer | null;
    level: number;
  }[];
}

export interface TradeRoute {
  routeId: string;
  destination: { type: "base"; owner: PublicPlayer };
  lengthMeters: number;
  hexes: RouteHex[];
  capacityPerDay: number;
  freeCapacityToday: number;
}

export interface Trade {
  goods: number;
  goodsPerDay: number;
  storageLimit: number;
  baseHex: string | null;
  canMoveBaseAtMs: number | null;
  routes: TradeRoute[];
  shipments: { shipmentId: string; routeId: string; amount: number; departedAtMs: number; arrivesAtMs: number }[];
}

export interface DemoTown {
  territory: Territory;
  places: Places;
  trade: Trade;
}
