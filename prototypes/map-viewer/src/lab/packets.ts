import { cumulativeDistances, pointAlongPath, type LabFeature, type LngLat } from "./geo.ts";
import { YOUR_PLAYER_ID, type Resource, type TradeRoute } from "./scenario.ts";

export interface PacketRoute {
  path: LngLat[];
  cumulative: number[];
  length: number;
  resources: Resource[];
}

export function toPacketRoute(route: TradeRoute): PacketRoute {
  const cumulative = cumulativeDistances(route.path);
  return {
    path: route.path,
    cumulative,
    length: cumulative[cumulative.length - 1] ?? 0,
    resources: route.shipments.filter((shipment) => shipment.ownerId === YOUR_PLAYER_ID).map((shipment) => shipment.resource),
  };
}

export function packetFeatures(route: PacketRoute, travelled: number): LabFeature[] {
  if (route.length === 0) return [];
  const spacing = route.length / Math.max(1, route.resources.length);
  return route.resources.map((resource, index) => ({
    type: "Feature",
    geometry: {
      type: "Point",
      coordinates: pointAlongPath(route.path, route.cumulative, (travelled + index * spacing) % route.length),
    },
    properties: { resource },
  }));
}
