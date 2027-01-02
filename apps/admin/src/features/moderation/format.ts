import { element } from "../../shared/dom.ts";
import { language, t } from "../../shared/i18n.ts";
import { fastestStretch } from "./fastestStretch.ts";
import type { ReviewPoint, Signal } from "./types.ts";

const METERS_PER_KILOMETER = 1000;
const MS_PER_MINUTE = 60_000;
const MS_PER_HOUR = 3_600_000;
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

export function topSpeed(points: readonly ReviewPoint[]): string {
  const { meters, durationMs } = fastestStretch(points);
  return meters === 0 ? t("admin.value.none") : speed(meters, durationMs);
}
