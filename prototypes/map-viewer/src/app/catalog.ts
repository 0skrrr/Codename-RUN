import looksCatalog from "../../../../packages/live-settings/catalog/looks.json" with { type: "json" };
import rulesCatalog from "../../../../packages/live-settings/catalog/rules.json" with { type: "json" };
import themeCatalog from "../../../../packages/live-settings/catalog/theme.json" with { type: "json" };
import type { ModeTheme, ThemeMode } from "../../../../apps/client/src/shared/theme/types.ts";

export const THEME_MODES: readonly ThemeMode[] = ["light", "dark"];
export type SettingValue = string | number | boolean | readonly string[];
export type SettingValues = Readonly<Record<string, SettingValue>>;

export interface CatalogSetting {
  name: string;
  kind: string;
  default: unknown;
  min?: number;
  max?: number;
  step?: number;
  unit?: string;
}

export interface CatalogGroup {
  id: string;
  settings: readonly CatalogSetting[];
}

const MODE_PLACEHOLDER = "{mode}";

export const THEME_GROUPS: readonly CatalogGroup[] = themeCatalog.groups.filter((group) => group.id.includes(MODE_PLACEHOLDER));
export const LOOK_IDS: readonly string[] = looksCatalog.map((look) => look.id);

export function settingKey(group: CatalogGroup, setting: CatalogSetting, mode: ThemeMode): string {
  return `${group.id.replace(MODE_PLACEHOLDER, mode)}.${setting.name}`;
}

export function defaultThemeValues(): SettingValues {
  return Object.fromEntries(
    THEME_GROUPS.flatMap((group) =>
      group.settings.flatMap((setting) =>
        THEME_MODES.map((mode) => [settingKey(group, setting, mode), defaultFor(setting, mode)] as const),
      ),
    ),
  );
}

export function lookValues(lookId: string): SettingValues {
  const look = looksCatalog.find((candidate) => candidate.id === lookId);
  return { ...defaultThemeValues(), ...(look?.settings as SettingValues | undefined) };
}

export function themeFor(values: SettingValues, mode: ThemeMode): ModeTheme {
  return nested(values, `theme.${mode}.`) as ModeTheme;
}

export function ruleSetting(key: string): CatalogSetting {
  const group = rulesCatalog.groups.find(({ id }) => key.startsWith(`${id}.`) && !key.slice(id.length + 1).includes("."));
  const setting = (group?.settings as readonly CatalogSetting[] | undefined)?.find(({ name }) => `${group?.id}.${name}` === key);
  if (!setting) throw new Error(`No ${key} in the rules catalog`);
  return setting;
}

export function ruleNumber(key: string): number {
  const value = ruleSetting(key).default;
  if (typeof value !== "number") throw new Error(`${key} is not a number`);
  return value;
}

function defaultFor(setting: CatalogSetting, mode: ThemeMode): SettingValue {
  return (setting.default as Record<ThemeMode, SettingValue>)[mode];
}

function nested(values: SettingValues, prefix: string): unknown {
  const root: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(values)) {
    if (!key.startsWith(prefix)) continue;
    const path = key.slice(prefix.length).split(".");
    const name = path.pop() as string;
    const parent = path.reduce((node, part) => (node[part] ??= {}) as Record<string, unknown>, root);
    parent[name] = value;
  }
  return root;
}
