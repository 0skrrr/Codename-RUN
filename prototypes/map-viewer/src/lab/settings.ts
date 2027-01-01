import { CONTROL_GROUPS, type Control } from "./controlGroups.ts";
import { DEFAULT_SETTINGS, type SettingKey, type Settings } from "./settingsSchema.ts";

export { CONTROL_GROUPS, type Control, type ControlGroup } from "./controlGroups.ts";
export * from "./settingsSchema.ts";

const HIDDEN_NUMBER_LIMITS: Partial<Record<SettingKey, readonly [number, number]>> = {
  "scenario.centerLongitude": [-180, 180],
  "scenario.centerLatitude": [-85, 85],
};

const COLOR_PATTERN = /^#[0-9a-f]{6}$/i;
const CONTROLS_BY_KEY: ReadonlyMap<SettingKey, Control> = new Map(
  CONTROL_GROUPS.flatMap((group) => group.controls).map((control) => [control.key, control]),
);

export function sanitizeSettings(input: unknown): Settings {
  const source = typeof input === "object" && input !== null ? (input as Record<string, unknown>) : {};
  const result: Record<string, unknown> = { ...DEFAULT_SETTINGS };
  for (const key of Object.keys(DEFAULT_SETTINGS) as SettingKey[]) {
    const value = source[key];
    if (isValidValue(key, value)) result[key] = value;
  }
  return result as unknown as Settings;
}

function isValidValue(key: SettingKey, value: unknown): boolean {
  const control = CONTROLS_BY_KEY.get(key);
  if (!control) return isValidHiddenNumber(key, value);
  if (control.kind === "toggle") return typeof value === "boolean";
  if (control.kind === "color") return typeof value === "string" && COLOR_PATTERN.test(value);
  if (control.kind === "choice") return typeof value === "string" && control.options.includes(value);
  return typeof value === "number" && Number.isFinite(value) && value >= control.min && value <= control.max;
}

function isValidHiddenNumber(key: SettingKey, value: unknown): boolean {
  const limits = HIDDEN_NUMBER_LIMITS[key];
  if (!limits || typeof value !== "number" || !Number.isFinite(value)) return false;
  return value >= limits[0] && value <= limits[1];
}

export function tradeRouteResolution(settings: Settings): number {
  return settings["tradeRoutes.hexFollowsGrid"] ? settings["hexGrid.resolution"] : settings["tradeRoutes.hexResolution"];
}
