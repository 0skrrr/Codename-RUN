import { latLngToCell } from "h3-js";
import type { PublicPlayer, StrategicPoint } from "../../../../apps/client/src/shared/api/types.ts";
import type { OwnedHexState } from "./capture.ts";

const DEMO_LEVEL = 1;
const DEMO_POINTS = [
  { name: "Zlínský zámek", latitude: 49.2256, longitude: 17.669 },
  { name: "Mrakodrap 21", latitude: 49.2222, longitude: 17.6577 },
  { name: "Zlínská ZOO Lešná", latitude: 49.2743, longitude: 17.7147 },
];

export function strategicPoints(
  owned: ReadonlyMap<string, OwnedHexState>,
  players: readonly PublicPlayer[],
  resolution: number,
): StrategicPoint[] {
  return DEMO_POINTS.map((point) => {
    const holder = owned.get(latLngToCell(point.latitude, point.longitude, resolution))?.ownerNumber;
    const owner = players.find(({ number }) => number === holder) ?? null;
    return { pointId: `demo-${point.name}`, ...point, owner, level: owner ? DEMO_LEVEL : 0 };
  });
}
