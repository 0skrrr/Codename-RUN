import { setPrivateZone } from "../../shared/api/commands.ts";
import type { PrivateZone } from "../../shared/api/types.ts";
import { attempt } from "../../shared/connection.ts";
import { el } from "../../shared/dom.ts";
import { formatNumber, t } from "../../shared/i18n.ts";
import type { LngLat } from "../map/types.ts";

const SMALLEST_METERS = 100;
const STEP_METERS = 50;
const USUAL_METERS = 300;
const METERS_PER_DEGREE = 111_195;
const CIRCLE_POINTS = 48;

export interface ZonePicker {
  readonly content: HTMLElement[];
  readonly circle: () => LngLat[];
}

export function zonePicker(
  center: () => LngLat,
  current: PrivateZone | null,
  maxMeters: number,
  onResize: () => void,
  onSaved: () => void,
): ZonePicker {
  const meters = Math.min(current?.radiusMeters ?? USUAL_METERS, maxMeters);
  const shown = el("output", {}, t("zone.meters", { meters: formatNumber(meters) }));
  const range = el("input", {
    type: "range",
    min: String(Math.min(SMALLEST_METERS, maxMeters)),
    max: String(maxMeters),
    step: String(STEP_METERS),
    value: String(meters),
  });
  range.addEventListener("input", () => {
    shown.textContent = t("zone.meters", { meters: formatNumber(range.valueAsNumber) });
    onResize();
  });
  const message = el("p", { class: "problem", role: "alert" });
  const save = el("button", { type: "button", class: "primary" }, t("zone.save"));
  save.addEventListener("click", () => {
    const [longitude, latitude] = center();
    const zone = { longitude, latitude, radiusMeters: range.valueAsNumber };
    void attempt(save, message, () => setPrivateZone(zone)).then((isDone) => isDone && onSaved());
  });
  return {
    content: [
      el("h2", {}, t("zone.title")),
      el("p", {}, t("zone.pickText")),
      el("label", { class: "field" }, el("span", {}, t("zone.size"), " ", shown), range),
      message,
      save,
    ],
    circle: () => circleAround(center(), range.valueAsNumber),
  };
}

export function circleAround([longitude, latitude]: LngLat, meters: number): LngLat[] {
  const height = meters / METERS_PER_DEGREE;
  const width = height / Math.cos((latitude * Math.PI) / 180);
  return Array.from({ length: CIRCLE_POINTS + 1 }, (_, index): LngLat => {
    const angle = (index / CIRCLE_POINTS) * 2 * Math.PI;
    return [longitude + width * Math.cos(angle), latitude + height * Math.sin(angle)];
  });
}
