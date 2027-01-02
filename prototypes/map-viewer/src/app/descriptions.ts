import type { PublicPlayer } from "../../../../apps/client/src/shared/api/types.ts";
import { t } from "../i18n.ts";
import type { DemoTown } from "./demoTown.ts";

export function hexDescription(town: DemoTown, cell: string): string {
  for (const { owner, hexes } of town.territory.owners) {
    const strength = hexes.find(([hex]) => hex === cell)?.[1];
    if (strength !== undefined) return t("appView.hex.owned", { owner: playerName(owner), strength });
  }
  return t("appView.hex.free");
}

export function routeDescription(town: DemoTown, routeId: string): string {
  const route = town.trade.routes.find((candidate) => candidate.routeId === routeId);
  if (!route) return "";
  const { destination, lengthMeters, capacityPerDay, freeCapacityToday } = route;
  return t("appView.route", {
    destination: destination.type === "base" ? playerName(destination.owner) : destination.name,
    length: lengthMeters,
    capacity: capacityPerDay,
    free: freeCapacityToday,
  });
}

function playerName({ isMe, name, number }: PublicPlayer): string {
  return isMe ? t("appView.you") : (name ?? t("appView.player", { number }));
}
