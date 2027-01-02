import type { Places, StrategicPoint } from "../../../shared/api/types.ts";
import { collect, hexCenter, type MapFeatures, pointFeature } from "./features.ts";
import type { IconName } from "./icons.ts";

const BASE_ORDER = 1;
const POINT_ORDER = 2;

export function placeFeatures({ bases, strategicPoints }: Places): MapFeatures {
  return collect([
    ...strategicPoints.map((point) =>
      pointFeature([point.longitude, point.latitude], {
        icon: pointIcon(point),
        order: POINT_ORDER,
      }),
    ),
    ...bases.map(({ hex, owner }) => {
      const icon: IconName = owner.isMe ? "base-me" : "base-rival";
      return pointFeature(hexCenter(hex), { icon, order: BASE_ORDER });
    }),
  ]);
}

function pointIcon({ owner }: StrategicPoint): IconName {
  if (!owner) return "point-free";
  return owner.isMe ? "point-me" : "point-rival";
}
