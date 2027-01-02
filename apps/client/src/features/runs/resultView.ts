import type { RunResult } from "../../shared/api/types.ts";
import type { Fact } from "../../shared/facts.ts";
import { formatNumber, language, t } from "../../shared/i18n.ts";
import { formatDistance } from "./format.ts";

const COUNTS = [
  "claimedHexes",
  "loopHexes",
  "takenHexes",
  "strengthenedHexes",
  "weakenedHexes",
  "startedHexes",
  "visitedPoints",
  "strengthenedRouteHexes",
] as const satisfies readonly (keyof RunResult)[];

export function resultFacts(result: RunResult): Fact[] {
  const counts = COUNTS.filter((name) => result[name] > 0).map(
    (name): Fact => [t(`runs.result.${name}`), formatNumber(result[name])],
  );
  const isPartlyCounted = result.countedDistanceMeters < result.distanceMeters;
  if (result.status !== "counted" || !isPartlyCounted) return counts;
  const counted = formatDistance(result.countedDistanceMeters, language);
  return [...counts, [t("runs.result.countedDistance"), counted]];
}

export function reasonText(reason: string | null): string {
  if (!reason) return "";
  const key = `runs.reason.${reason}`;
  const text = t(key);
  return text === key ? t("runs.reason.unknown") : text;
}
