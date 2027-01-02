import { t } from "../../shared/i18n.ts";
import type { ReviewPoint } from "./types.ts";

const SVG = "http://www.w3.org/2000/svg";
const SIZE = 400;
const PADDING = 16;
const MARK_RADIUS = 6;

export function trackMap(points: readonly ReviewPoint[]): SVGElement {
  const place = projection(points);
  const map = shape("svg", { viewBox: `0 0 ${SIZE} ${SIZE}`, class: "track-map", role: "img" });
  map.setAttribute("aria-label", t("admin.runs.map"));
  map.append(shape("path", { class: "track", d: path(points, place, () => true) }));
  map.append(shape("path", { class: "mocked", d: path(points, place, (point) => point.isMock) }));
  const [first, last] = [points[0], points.at(-1)];
  if (first && last) {
    map.append(mark("start", place(first)), mark("end", place(last)));
  }
  return map;
}

type Place = (point: ReviewPoint) => readonly [number, number];

function projection(points: readonly ReviewPoint[]): Place {
  const latitudes = points.map((point) => point.latitude);
  const longitudes = points.map((point) => point.longitude);
  const [south, north] = [smallest(latitudes), -smallest(latitudes.map((value) => -value))];
  const [west, east] = [smallest(longitudes), -smallest(longitudes.map((value) => -value))];
  const narrowing = Math.cos((((south + north) / 2) * Math.PI) / 180);
  const extent = Math.max((east - west) * narrowing, north - south) || 1;
  const scale = (SIZE - 2 * PADDING) / extent;
  const left = (SIZE - (east - west) * narrowing * scale) / 2;
  const top = (SIZE - (north - south) * scale) / 2;
  return (point) => [
    left + (point.longitude - west) * narrowing * scale,
    top + (north - point.latitude) * scale,
  ];
}

function smallest(values: readonly number[]): number {
  return values.reduce((least, value) => Math.min(least, value), Number.POSITIVE_INFINITY);
}

function path(
  points: readonly ReviewPoint[],
  place: Place,
  isShown: (point: ReviewPoint) => boolean,
): string {
  let isDrawing = false;
  return points
    .map((point) => {
      const command = isDrawing && !point.startsSegment ? "L" : "M";
      isDrawing = isShown(point);
      return isDrawing ? command + place(point).map((value) => value.toFixed(1)).join(" ") : "";
    })
    .join("");
}

function mark(name: string, [x, y]: readonly [number, number]): SVGElement {
  return shape("circle", { class: name, cx: String(x), cy: String(y), r: String(MARK_RADIUS) });
}

function shape(tag: string, attributes: Readonly<Record<string, string>>): SVGElement {
  const created = document.createElementNS(SVG, tag);
  for (const [name, value] of Object.entries(attributes)) created.setAttribute(name, value);
  return created;
}
