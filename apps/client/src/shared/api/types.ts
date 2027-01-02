export interface PublicPlayer {
  readonly playerId: string;
  readonly number: number;
  readonly name: string | null;
  readonly isMe: boolean;
}

export type OwnedHex = readonly [cell: string, strength: number];

export interface OwnerTerritory {
  readonly owner: PublicPlayer;
  readonly hexes: readonly OwnedHex[];
}

export interface Territory {
  readonly resolution: number;
  readonly owners: readonly OwnerTerritory[];
}

export interface HexDetail {
  readonly hex: string;
  readonly owner: PublicPlayer | null;
  readonly strengthPercent: number;
  readonly fadesAtMs: number | null;
  readonly myProgressPercent: number;
  readonly isBase: boolean;
}

export interface Base {
  readonly owner: PublicPlayer;
  readonly hex: string;
}

export interface StrategicPoint {
  readonly pointId: string;
  readonly name: string;
  readonly latitude: number;
  readonly longitude: number;
  readonly owner: PublicPlayer | null;
  readonly level: number;
}

export interface Places {
  readonly bases: readonly Base[];
  readonly strategicPoints: readonly StrategicPoint[];
}

export type RouteHex = readonly [cell: string, capacity: number];

export type TradeDestination =
  | { readonly type: "base"; readonly owner: PublicPlayer }
  | { readonly type: "strategicPoint"; readonly pointId: string; readonly name: string };

export interface TradeRoute {
  readonly routeId: string;
  readonly destination: TradeDestination;
  readonly lengthMeters: number;
  readonly hexes: readonly RouteHex[];
  readonly capacityPerDay: number;
  readonly freeCapacityToday: number;
}

export interface Shipment {
  readonly shipmentId: string;
  readonly routeId: string;
  readonly amount: number;
  readonly departedAtMs: number;
  readonly arrivesAtMs: number;
}

export interface Trade {
  readonly goods: number;
  readonly goodsPerDay: number;
  readonly storageLimit: number;
  readonly baseHex: string | null;
  readonly canMoveBaseAtMs: number | null;
  readonly routes: readonly TradeRoute[];
  readonly shipments: readonly Shipment[];
}

export interface Standing {
  readonly rank: number;
  readonly player: PublicPlayer;
  readonly hexes: number;
  readonly strategicPoints: number;
  readonly deliveredGoods: number;
  readonly score: number;
}

export interface Standings {
  readonly top: readonly Standing[];
  readonly me: Standing | null;
}

export interface PrivateZone {
  readonly latitude: number;
  readonly longitude: number;
  readonly radiusMeters: number;
}

export interface Me {
  readonly playerId: string;
  readonly number: number;
  readonly name: string | null;
  readonly hexes: number;
  readonly strategicPoints: number;
  readonly score: number;
  readonly rank: number | null;
  readonly goods: number;
  readonly isLimited: boolean;
  readonly privateZone: PrivateZone | null;
  readonly holiday: { readonly endsAtMs: number | null; readonly daysLeftThisYear: number };
}

export type RunResultStatus = "processing" | "counted" | "held" | "rejected" | "unknown";

export interface RunResult {
  readonly status: RunResultStatus;
  readonly reason: string | null;
  readonly distanceMeters: number;
  readonly countedDistanceMeters: number;
  readonly claimedHexes: number;
  readonly loopHexes: number;
  readonly takenHexes: number;
  readonly strengthenedHexes: number;
  readonly weakenedHexes: number;
  readonly startedHexes: number;
  readonly visitedPoints: number;
  readonly tradeRouteId: string | null;
  readonly strengthenedRouteHexes: number;
}

export interface MapArea {
  readonly id: string;
  readonly name: string;
  readonly version: string;
  readonly bounds: {
    readonly west: number;
    readonly south: number;
    readonly east: number;
    readonly north: number;
  };
  readonly center: { readonly longitude: number; readonly latitude: number };
}

export interface RunSummary {
  readonly runId: string;
  readonly platform: string;
  readonly startedAtMs: number;
  readonly finishedAtMs: number;
  readonly result?: RunResult;
}

export interface RunList {
  readonly runs: readonly RunSummary[];
  readonly next: string | null;
}

export interface Watch {
  readonly watchId: string;
  readonly linkedAtMs: number;
  readonly lastUsedAtMs: number;
}

export interface WatchList {
  readonly watches: readonly Watch[];
}
