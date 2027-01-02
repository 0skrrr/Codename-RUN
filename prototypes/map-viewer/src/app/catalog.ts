import looksCatalog from "../../../../packages/live-settings/catalog/looks.json" with { type: "json" };
import rulesCatalog from "../../../../packages/live-settings/catalog/rules.json" with { type: "json" };
import themeCatalog from "../../../../packages/live-settings/catalog/theme.json" with { type: "json" };

export const THEME_MODES = ["light", "dark"] as const;
export type ThemeMode = (typeof THEME_MODES)[number];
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

export function themeFor<Theme>(values: SettingValues, mode: ThemeMode): Theme {
  return nested(values, `theme.${mode}.`) as Theme;
}

export function ruleNumber(key: string): number {
  const value = rulesCatalog.groups
    .flatMap((group) => group.settings.map((setting) => ({ key: `${group.id}.${setting.name}`, value: setting.default })))
    .find((candidate) => candidate.key === key)?.value;
  if (typeof value !== "number") throw new Error(`No number ${key} in the rules catalog`);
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
