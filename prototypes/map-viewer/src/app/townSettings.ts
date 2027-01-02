import { type CatalogSetting, ruleNumber, ruleSetting } from "./catalog.ts";
import type { DemoTownOptions } from "./demoTown.ts";

export interface TownSetting {
  key: string;
  labelKey: string;
  default: number;
  min: number;
  max: number;
  step: number;
  unit?: string;
}

export type TownValues = Readonly<Record<string, number>>;

const HEX_RESOLUTION = 11;
const FULL_STEP_PERCENT = 100;
const SLIDER_RANGE = 5;
const LOOP_RULE = "rules.loops.maxHexes";
const STRENGTH_RULE = "rules.hexes.maxStrength";
const CAPACITY_RULE = "rules.trade.capacityPerRun";
const MAX_CAPACITY_RULE = "rules.trade.maxCapacity";
const ADJUSTABLE_RULES = [STRENGTH_RULE, LOOP_RULE, CAPACITY_RULE, MAX_CAPACITY_RULE];

const SCENE_SETTINGS: readonly TownSetting[] = [
  { key: "seed", labelKey: "appView.town.seed", default: 7, min: 1, max: 100, step: 1 },
  { key: "players", labelKey: "appView.town.players", default: 9, min: 1, max: 30, step: 1 },
  { key: "runsPerPlayer", labelKey: "appView.town.runsPerPlayer", default: 6, min: 1, max: 30, step: 1 },
  { key: "loopRadiusMeters", labelKey: "appView.town.loopRadius", default: 450, min: 100, max: 1_500, step: 50, unit: "m" },
  { key: "tradeRoutes", labelKey: "appView.town.tradeRoutes", default: 3, min: 0, max: 10, step: 1 },
];

export const TOWN_SETTINGS: readonly TownSetting[] = [...SCENE_SETTINGS, ...ADJUSTABLE_RULES.map(ruleControl)];

export function defaultTownValues(): TownValues {
  return Object.fromEntries(TOWN_SETTINGS.map((setting) => [setting.key, setting.default]));
}

export function fullStrengthPercent(values: TownValues): number {
  return numberOf(values, STRENGTH_RULE) * FULL_STEP_PERCENT;
}

export function townOptions(values: TownValues, nowMs: number): DemoTownOptions {
  return {
    seed: numberOf(values, "seed"),
    players: numberOf(values, "players"),
    runsPerPlayer: numberOf(values, "runsPerPlayer"),
    loopRadiusMeters: numberOf(values, "loopRadiusMeters"),
    tradeRoutes: numberOf(values, "tradeRoutes"),
    nowMs,
    rules: {
      resolution: HEX_RESOLUTION,
      maxStrength: numberOf(values, STRENGTH_RULE),
      maxLoopHexes: numberOf(values, LOOP_RULE),
      capacityPerRun: numberOf(values, CAPACITY_RULE),
      maxCapacity: Math.max(numberOf(values, MAX_CAPACITY_RULE), numberOf(values, CAPACITY_RULE)),
      goodsPerHexPerDay: ruleNumber("rules.trade.goodsPerHexPerDay"),
      storageLimit: ruleNumber("rules.trade.storageLimit"),
      speedKmh: ruleNumber("rules.trade.speedKmh"),
    },
  };
}

function ruleControl(key: string): TownSetting {
  const { min, max, step }: CatalogSetting = ruleSetting(key);
  const value = ruleNumber(key);
  return { key, labelKey: `admin.setting.${key}`, default: value, min: min ?? 0, max: sliderMax(value, max), step: step ?? 1 };
}

function sliderMax(value: number, max = Number.POSITIVE_INFINITY): number {
  return Math.min(max, value * SLIDER_RANGE);
}

function numberOf(values: TownValues, key: string): number {
  const value = values[key];
  if (value === undefined) throw new Error(`Unknown town setting ${key}`);
  return value;
}
