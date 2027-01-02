import { element } from "../../shared/dom.ts";
import { language, t } from "../../shared/i18n.ts";
import type { ReviewPoint, Signal } from "./types.ts";

const METERS_PER_KILOMETER = 1000;
const MS_PER_MINUTE = 60_000;
const MS_PER_HOUR = 3_600_000;
const EARTH_RADIUS_METERS = 6_371_000;
const TOP_SPEED_WINDOW_MS = 30_000;
const short = new Intl.NumberFormat(language, { maximumFractionDigits: 1 });

export function playerName(name: string | null, number?: number): string {
  if (name) return name;
  return number === undefined ? t("admin.players.unnamed") : t("admin.players.numbered", { number: String(number) });
}

export function kilometers(meters: number): string {
  return t("admin.runs.kilometers", { value: short.format(meters / METERS_PER_KILOMETER) });
}

export function speed(meters: number, durationMs: number): string {
  const kmh = durationMs > 0 ? meters / METERS_PER_KILOMETER / (durationMs / MS_PER_HOUR) : 0;
  return t("admin.runs.speed", { value: short.format(kmh) });
}

export function duration(durationMs: number): string {
  return t("admin.runs.minutes", { value: short.format(durationMs / MS_PER_MINUTE) });
}

export function signalList(signals: readonly Signal[]): HTMLElement {
  const items = signals.map((signal) =>
    element(
      "li",
      {},
      t(`admin.signal.${signal.code}`, { value: short.format(signal.value) }),
      element("span", { className: "badge" }, t("admin.signal.points", { points: String(signal.points) })),
    ),
  );
  return element("ul", { className: "signals" }, ...items);
}

export function metersBetween(from: ReviewPoint, to: ReviewPoint): number {
  const radians = Math.PI / 180;
  const middle = ((from.latitude + to.latitude) / 2) * radians;
  const east = (to.longitude - from.longitude) * radians * Math.cos(middle);
  const north = (to.latitude - from.latitude) * radians;
  return Math.hypot(east, north) * EARTH_RADIUS_METERS;
}

export function topSpeed(points: readonly ReviewPoint[]): string {
  let start = 0;
  let meters = 0;
  let best = { meters: 0, durationMs: 1 };
  for (let end = 1; end < points.length; end++) {
    const [previous, current] = [points[end - 1], points[end]];
    if (!previous || !current) break;
    if (current.startsSegment) {
      start = end;
      meters = 0;
      continue;
    }
    meters += metersBetween(previous, current);
    while (start + 1 < end && current.atMs - (points[start + 1]?.atMs ?? 0) >= TOP_SPEED_WINDOW_MS) {
      meters -= metersBetween(points[start] as ReviewPoint, points[start + 1] as ReviewPoint);
      start++;
    }
    const durationMs = current.atMs - (points[start]?.atMs ?? 0);
    const isLongEnough = durationMs >= TOP_SPEED_WINDOW_MS;
    if (isLongEnough && meters / durationMs > best.meters / best.durationMs) best = { meters, durationMs };
  }
  return best.meters === 0 ? t("admin.value.none") : speed(best.meters, best.durationMs);
}
