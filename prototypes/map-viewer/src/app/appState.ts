import type { ThemeMode } from "../../../../apps/client/src/shared/theme/types.ts";
import { defaultThemeValues, LOOK_IDS, lookValues, type SettingValue, type SettingValues, THEME_MODES } from "./catalog.ts";
import { defaultTownValues, TOWN_SETTINGS, type TownValues } from "./townSettings.ts";

export interface AppState {
  mode: ThemeMode;
  look: string;
  isPhoneSized: boolean;
  theme: SettingValues;
  town: TownValues;
}

const STORAGE_KEY = "codename-run.app-view";
const COLOR = /^#[0-9a-f]{6}$/i;

export function defaultState(): AppState {
  return {
    mode: "light",
    look: LOOK_IDS[0] ?? "",
    isPhoneSized: false,
    theme: defaultThemeValues(),
    town: defaultTownValues(),
  };
}

export function changedTheme({ look, theme }: AppState): SettingValues {
  const original = lookValues(look);
  return Object.fromEntries(
    Object.entries(theme).filter(([key, value]) => JSON.stringify(value) !== JSON.stringify(original[key])),
  );
}

export function serializeState(state: AppState): string {
  const { mode, look, isPhoneSized } = state;
  const defaultTown = defaultTownValues();
  const town = Object.fromEntries(Object.entries(state.town).filter(([key, value]) => value !== defaultTown[key]));
  return JSON.stringify({ mode, look, isPhoneSized, theme: changedTheme(state), town });
}

export function parseState(text: string | null): AppState {
  const saved = readObject(text);
  const defaults = defaultState();
  const look = LOOK_IDS.find((id) => id === saved.look) ?? defaults.look;
  return {
    mode: THEME_MODES.find((mode) => mode === saved.mode) ?? defaults.mode,
    look,
    isPhoneSized: saved.isPhoneSized === true,
    theme: { ...lookValues(look), ...knownTheme(saved.theme) },
    town: { ...defaults.town, ...knownTown(saved.town) },
  };
}

export function loadState(): AppState {
  return parseState(localStorage.getItem(STORAGE_KEY));
}

export function saveState(state: AppState): void {
  localStorage.setItem(STORAGE_KEY, serializeState(state));
}

function readObject(text: string | null): Record<string, unknown> {
  try {
    return asObject(JSON.parse(text ?? "{}"));
  } catch {
    return {};
  }
}

function asObject(value: unknown): Record<string, unknown> {
  return typeof value === "object" && value !== null ? (value as Record<string, unknown>) : {};
}

function knownTheme(saved: unknown): SettingValues {
  const defaults = defaultThemeValues();
  return Object.fromEntries(
    Object.entries(asObject(saved)).filter((entry): entry is [string, SettingValue] => isLike(defaults[entry[0]], entry[1])),
  );
}

function isLike(known: SettingValue | undefined, value: unknown): boolean {
  if (Array.isArray(known)) return Array.isArray(value) && value.length > 0 && value.every((item) => COLOR.test(String(item)));
  if (typeof known === "string") return COLOR.test(String(value));
  return known !== undefined && typeof value === typeof known;
}

function knownTown(saved: unknown): TownValues {
  const values = asObject(saved);
  return Object.fromEntries(
    TOWN_SETTINGS.flatMap(({ key, min, max }) => {
      const value = values[key];
      return typeof value === "number" && value >= min && value <= max ? [[key, value]] : [];
    }),
  );
}
